use std::sync::{Arc, Mutex};
use std::time::Duration;

use spectra_secret::FakeStore;

use super::run::{keep, start};
use super::*;
use crate::secret::SecretStore;
use crate::store::{self, Stored};

/// A vault-like kind: a master password, then a second factor;
/// unlock asks the master password only.
struct TwoFactor;

impl LoginFlow for TwoFactor {
    fn methods(&self) -> Vec<Method> {
        vec![Method::Password]
    }

    fn run<'a>(&'a self, form: Form, io: &'a mut Io) -> BoxFuture<'a, Result<SignedIn, FlowError>> {
        Box::pin(async move {
            let pw = match form.secret("password") {
                Some(p) => p.to_string(),
                None => io.secret("password", "Master password").await?,
            };
            if pw != "right" {
                return Err(FlowError("auth"));
            }
            if form.purpose == Purpose::Unlock {
                return Ok(SignedIn::default());
            }
            let code = io.code("totp", "your authenticator app").await?;
            if code != "123456" {
                return Err(FlowError("code"));
            }
            let mut fields = Fields::new();
            fields.insert("email".into(), "me@example.net".into());
            Ok(SignedIn {
                secrets: vec![(None, "refresh-token".into())],
                fields,
                server: Some("Vaultwarden 1.32".into()),
            })
        })
    }
}

/// A browser kind: shows the address, waits for the paste.
struct Browser;

impl LoginFlow for Browser {
    fn methods(&self) -> Vec<Method> {
        vec![Method::Browser, Method::Token]
    }

    fn run<'a>(&'a self, _: Form, io: &'a mut Io) -> BoxFuture<'a, Result<SignedIn, FlowError>> {
        Box::pin(async move {
            io.show(Step::Browser {
                url: "https://sso.example.net/auth".into(),
                redirect: Some("http://localhost/x".into()),
                paste: true,
            });
            let back = io.pasted().await?;
            Ok(SignedIn {
                secrets: vec![(None, back.rsplit('=').next().unwrap().into())],
                ..Default::default()
            })
        })
    }
}

type Seen = Arc<Mutex<Vec<Step>>>;

fn form(purpose: Purpose) -> Form {
    Form {
        kind: "bitwarden".into(),
        name: "vault".into(),
        purpose,
        ..Default::default()
    }
}

/// Runs `flow`, answering each step with `answer`; the outcome and steps.
fn drive(
    flow: Arc<dyn LoginFlow>,
    f: Form,
    answer: impl Fn(&Step) -> Option<Input> + Send + 'static,
) -> (Result<SignedIn, FlowError>, Vec<Step>) {
    let seen: Seen = Arc::default();
    let (tx, rx) = std::sync::mpsc::channel();
    let (stx, srx) = std::sync::mpsc::channel::<Step>();
    let s2 = seen.clone();
    let mut run = start(
        flow,
        f,
        7,
        move |round, s| {
            assert_eq!(round, 7);
            s2.lock().unwrap().push(s.clone());
            let _ = stx.send(s);
        },
        move |_, r| {
            let _ = tx.send(r);
        },
    );
    loop {
        if let Ok(r) = rx.try_recv() {
            let steps = seen.lock().unwrap().clone();
            return (r, steps);
        }
        if let Ok(s) = srx.recv_timeout(Duration::from_millis(20)) {
            run.on_step(&s);
            if let Some(i) = answer(&s) {
                assert!(run.answer(i));
            }
        }
    }
}

#[test]
fn a_second_factor_is_asked_and_answered() {
    let mut f = form(Purpose::Login);
    f.secrets.insert("password".into(), "right".into());
    let (r, steps) = drive(Arc::new(TwoFactor), f, |s| match s {
        Step::Code { kind, .. } if kind == "totp" => Some(Input::Code(" 123456 ".into())),
        _ => None,
    });
    let s = r.unwrap();
    assert_eq!(s.server.as_deref(), Some("Vaultwarden 1.32"));
    assert!(matches!(steps[0], Step::Code { .. }));
    assert_eq!(steps[1], Step::Checking);
}

#[test]
fn a_wrong_code_fails_with_its_kind() {
    let mut f = form(Purpose::Login);
    f.secrets.insert("password".into(), "right".into());
    // Only the code step: answering the `Checking` after it raced the
    // flow's end (the answer then finds no one; flaky under load).
    let (r, _) = drive(Arc::new(TwoFactor), f, |s| {
        matches!(s, Step::Code { .. }).then(|| Input::Code("000000".into()))
    });
    assert_eq!(r.unwrap_err(), FlowError("code"));
}

#[test]
fn unlock_asks_the_master_password_and_keeps_nothing() {
    let (r, steps) = drive(Arc::new(TwoFactor), form(Purpose::Unlock), |s| match s {
        Step::Secret { field, .. } => Some(Input::Secret {
            field: field.clone(),
            value: "right".into(),
        }),
        _ => None,
    });
    assert_eq!(r.unwrap(), SignedIn::default());
    assert!(matches!(&steps[0], Step::Secret { label, .. } if label == "Master password"));
}

#[test]
fn cancel_ends_it() {
    let (r, _) = drive(Arc::new(TwoFactor), form(Purpose::Login), |_| {
        Some(Input::Cancel)
    });
    assert_eq!(r.unwrap_err(), FlowError::CANCELLED);
}

#[test]
fn a_browser_flow_takes_a_pasted_address() {
    let (r, steps) = drive(Arc::new(Browser), form(Purpose::Login), |s| match s {
        Step::Browser { paste: true, .. } => {
            Some(Input::Paste("http://localhost/x?code=abc".into()))
        }
        _ => None,
    });
    assert_eq!(r.unwrap().secrets, [(None, "abc".to_string())]);
    let mut v = crate::wire::SignInView {
        account: "vault".into(),
        ..Default::default()
    };
    v.apply(&steps[0]);
    assert_eq!(v.step, "browser");
    assert!(v.paste);
    assert_eq!(v.account, "vault");
}

#[test]
fn form_and_input_debug_leave_values_out() {
    let mut f = form(Purpose::Login);
    f.fields.insert("username".into(), "someone".into());
    f.secrets.insert("password".into(), "hunter2".into());
    let d = format!("{f:?} {:?}", Input::Code("424242".into()));
    for s in ["someone", "hunter2", "424242"] {
        assert!(!d.contains(s), "{d}");
    }
}

fn signed() -> SignedIn {
    let mut fields = Fields::new();
    fields.insert("username".into(), "me".into());
    SignedIn {
        secrets: vec![(None, "app-pw".into()), (Some("proxy".into()), "p".into())],
        fields,
        server: None,
    }
}

#[spectra_rt::test]
async fn keep_adds_the_account_and_its_secrets() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("calendar").join(store::FILE);
    let kr: Arc<dyn SecretStore> = Arc::new(FakeStore::default());
    let f = Form {
        name: "work".into(),
        ..Default::default()
    };
    let add = Stored {
        name: "work".into(),
        kind: "caldav".into(),
        ..Default::default()
    };
    keep("calendar", &file, &kr, &f, &signed(), Some(add.clone()))
        .await
        .unwrap();
    assert_eq!(
        kr.get("calendar/work").await.unwrap().as_deref(),
        Some("app-pw")
    );
    assert_eq!(
        kr.get("calendar/work/proxy").await.unwrap().as_deref(),
        Some("p")
    );
    let s = store::read(&file).unwrap();
    assert_eq!(s.find("work").unwrap().fields["username"], "me");
    // A taken name: nothing reaches the keyring.
    let kr2: Arc<dyn SecretStore> = Arc::new(FakeStore::default());
    assert_eq!(
        keep("calendar", &file, &kr2, &f, &signed(), Some(add)).await,
        Err("taken")
    );
    assert_eq!(kr2.get("calendar/work").await.unwrap(), None);
}

#[spectra_rt::test]
async fn keep_signs_a_config_account_in_without_writing_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(store::FILE);
    let kr: Arc<dyn SecretStore> = Arc::new(FakeStore::default());
    let f = Form {
        name: "declared".into(),
        ..Default::default()
    };
    let mut s = signed();
    s.fields.clear();
    keep("music", &file, &kr, &f, &s, None).await.unwrap();
    assert_eq!(
        kr.get("music/declared").await.unwrap().as_deref(),
        Some("app-pw")
    );
    assert!(!file.exists());
    // An unlock keeps nothing.
    let kr2: Arc<dyn SecretStore> = Arc::new(FakeStore::default());
    let mut f = f.clone();
    f.purpose = Purpose::Unlock;
    keep("vault", &file, &kr2, &f, &signed(), None)
        .await
        .unwrap();
    assert_eq!(kr2.get("vault/declared").await.unwrap(), None);
}

/// A kind with two second factors: picks one, then its code.
struct Pick;

impl LoginFlow for Pick {
    fn methods(&self) -> Vec<Method> {
        vec![Method::Password]
    }

    fn run<'a>(&'a self, _: Form, io: &'a mut Io) -> BoxFuture<'a, Result<SignedIn, FlowError>> {
        Box::pin(async move {
            let f = io.choose("factor", &["authenticator", "email"]).await?;
            let code = io.code(&f, "").await?;
            let mut fields = Fields::new();
            fields.insert("picked".into(), format!("{f}:{code}").into());
            Ok(SignedIn {
                fields,
                ..Default::default()
            })
        })
    }
}

#[test]
fn a_choice_is_asked_and_only_an_offered_one_counts() {
    let (r, steps) = drive(Arc::new(Pick), form(Purpose::Login), |s| match s {
        Step::Choose { .. } => Some(Input::Choose("email".into())),
        Step::Code { .. } => Some(Input::Code("42".into())),
        _ => None,
    });
    assert_eq!(r.unwrap().fields["picked"], "email:42");
    let mut v = crate::wire::SignInView::default();
    v.apply(&steps[0]);
    assert_eq!(v.step, "choose");
    assert_eq!(v.field.as_deref(), Some("factor"));
    assert_eq!(v.options, ["authenticator", "email"]);
    assert!(!format!("{:?}", Input::Choose("x".into())).contains('x'));
}
