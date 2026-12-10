use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use super::*;
use crate::flow::Input;

const BASE: &str = "https://cloud.example.invalid";

/// A fake Nextcloud: the poll answers 404 `pending` times, then the
/// credentials. Records (url, body).
type Log = Arc<Mutex<Vec<(String, String)>>>;

fn server(pending: usize, endpoint: &str) -> (Post, Log) {
    let log = Arc::new(Mutex::new(Vec::new()));
    let polls = Arc::new(AtomicUsize::new(0));
    let (l, endpoint) = (log.clone(), endpoint.to_string());
    let p: Post = Arc::new(move |url: String, body: String| {
        l.lock().unwrap().push((url.clone(), body));
        let (polls, endpoint) = (polls.clone(), endpoint.clone());
        Box::pin(async move {
            let reply = |status, body: String| Ok(Reply { status, body });
            if url == format!("{BASE}/index.php/login/v2") {
                return reply(
                    200,
                    format!(
                        r#"{{"poll":{{"token":"fake+token/1","endpoint":"{endpoint}"}},"login":"{BASE}/login/v2/flow/abc"}}"#
                    ),
                );
            }
            if url == endpoint {
                if polls.fetch_add(1, Ordering::SeqCst) < pending {
                    return reply(404, "[]".into());
                }
                return reply(
                    200,
                    format!(
                        r#"{{"server":"{BASE}","loginName":"anna","appPassword":"fake-app-pw"}}"#
                    ),
                );
            }
            reply(404, String::new())
        })
    });
    (p, log)
}

fn no_sleep() -> Sleep {
    Arc::new(|_| Box::pin(async {}))
}

fn form(url: &str) -> Form {
    let mut f = Form {
        kind: "nextcloud".into(),
        name: "cloud".into(),
        ..Default::default()
    };
    f.fields.insert("url".into(), url.into());
    f
}

#[spectra_rt::test]
async fn shows_the_page_then_brings_the_app_password() {
    let (p, log) = server(2, &format!("{BASE}/login/v2/poll"));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let s = seen.clone();
    let (mut io, _tx) = Io::new(move |st| s.lock().unwrap().push(st));
    let flow = LoginV2 {
        post: p,
        sleep: no_sleep(),
    };
    let got = flow
        .run(form(&format!("{BASE}/remote.php/dav/")), &mut io)
        .await
        .unwrap();
    assert_eq!(got.secrets, vec![(None, "fake-app-pw".to_string())]);
    assert_eq!(got.fields["username"], "anna");
    assert_eq!(got.fields["url"], BASE);
    assert_eq!(
        seen.lock().unwrap()[1],
        Step::Browser {
            url: format!("{BASE}/login/v2/flow/abc"),
            redirect: None,
            paste: false
        }
    );
    let log = log.lock().unwrap();
    assert_eq!(log.len(), 4, "start and three polls");
    assert_eq!(log[1].1, "token=fake%2Btoken%2F1");
    assert!(!format!("{got:?}").contains("fake-app-pw"));
}

#[spectra_rt::test]
async fn another_poll_origin_is_refused() {
    let (p, log) = server(0, "https://evil.example/poll");
    assert_eq!(begin(&p, BASE).await.unwrap_err(), V2Error::OtherOrigin);
    assert_eq!(log.lock().unwrap().len(), 1);
}

#[spectra_rt::test]
async fn wait_gives_up_after_twenty_minutes() {
    let (p, log) = server(usize::MAX, &format!("{BASE}/login/v2/poll"));
    let slept = Arc::new(Mutex::new(Duration::ZERO));
    let s2 = slept.clone();
    let sleep: Sleep = Arc::new(move |d| {
        *s2.lock().unwrap() += d;
        Box::pin(async {})
    });
    let s = begin(&p, BASE).await.unwrap();
    assert!(!format!("{s:?}").contains("token"));
    assert_eq!(wait(&p, &sleep, &s).await.unwrap_err(), V2Error::TimedOut);
    assert_eq!(*slept.lock().unwrap(), TIMEOUT);
    assert_eq!(log.lock().unwrap().len(), 1 + 400);
}

#[spectra_rt::test]
async fn cancel_ends_it_and_bad_addresses_are_refused() {
    let (p, _) = server(usize::MAX, &format!("{BASE}/login/v2/poll"));
    let flow = LoginV2 {
        post: p.clone(),
        sleep: no_sleep(),
    };
    let (mut io, tx) = Io::new(|_| {});
    tx.send(Input::Cancel).unwrap();
    assert_eq!(
        flow.run(form(BASE), &mut io).await.unwrap_err(),
        FlowError::CANCELLED
    );
    let (mut io, _tx) = Io::new(|_| {});
    assert_eq!(
        flow.run(form("http://cloud.example.invalid"), &mut io)
            .await
            .unwrap_err(),
        FlowError("bad_url")
    );
    assert!(matches!(
        begin(&p, "https://other.example.invalid").await,
        Err(V2Error::NoFlow(_))
    ));
}

#[test]
fn addresses() {
    assert_eq!(base_url("https://c.example/"), "https://c.example");
    assert_eq!(
        base_url("https://c.example/nc/remote.php/dav/"),
        "https://c.example/nc"
    );
    assert_eq!(
        base_url("https://c.example/index.php/apps"),
        "https://c.example"
    );
    assert!(check_url("https://c.example").is_ok());
    assert!(check_url("http://localhost:8080").is_ok());
    assert!(check_url("http://[::1]:8080").is_ok());
    assert!(check_url("http://c.example").is_err());
    assert!(check_url("https://").is_err());
    assert!(check_url("c.example").is_err());
    assert_eq!(
        origin("https://c.example:8443/x?y"),
        Some("https://c.example:8443")
    );
}
