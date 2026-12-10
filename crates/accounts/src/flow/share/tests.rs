use std::sync::Arc;

use spectra_secret::FakeStore;

use super::*;
use crate::model::Fields;
use crate::secret::SecretStore;

fn signed(user: &str) -> SignedIn {
    let mut fields = Fields::new();
    fields.insert("url".into(), "https://cloud.example.org".into());
    fields.insert("username".into(), user.into());
    SignedIn {
        secrets: vec![(None, "app-pw".into())],
        fields,
        server: Some("Nextcloud".into()),
    }
}

fn form(name: &str) -> Form {
    Form {
        kind: "nextcloud".into(),
        name: name.into(),
        ..Default::default()
    }
}

struct Files {
    _dir: tempfile::TempDir,
    app: std::path::PathBuf,
    shared: std::path::PathBuf,
}

fn files() -> Files {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().join("spectra/calendar/accounts.json");
    let shared = shared::beside(app.parent().unwrap());
    Files {
        _dir: dir,
        app,
        shared,
    }
}

#[spectra_rt::test]
async fn a_shared_sign_in_keeps_the_secret_once_for_every_app() {
    let f = files();
    let kr: Arc<dyn SecretStore> = Arc::new(FakeStore::default());
    let add = Stored {
        name: "cloud".into(),
        kind: "nextcloud".into(),
        ..Default::default()
    };
    let name = keep_shared(
        &f.app,
        &f.shared,
        &kr,
        &form("cloud"),
        &signed("alice"),
        Some(add),
    )
    .await
    .unwrap();
    assert_eq!(name, "nextcloud");
    assert_eq!(
        kr.get("spectra/nextcloud").await.unwrap().as_deref(),
        Some("app-pw")
    );
    // Nothing under the app's own key.
    assert_eq!(kr.get("calendar/cloud").await.unwrap(), None);
    let sh = shared::read(&f.shared).unwrap();
    let a = sh.find("nextcloud").unwrap();
    assert_eq!(
        (a.url.as_str(), a.user.as_str()),
        ("https://cloud.example.org", "alice")
    );
    let s = store::read(&f.app).unwrap();
    let c = s.find("cloud").unwrap();
    assert_eq!(c.shared(), Some("nextcloud"));
    assert_eq!(c.fields["username"], "alice");
    // No secret in either file.
    for p in [&f.app, &f.shared] {
        assert!(!std::fs::read_to_string(p).unwrap().contains("app-pw"));
    }
}

#[spectra_rt::test]
async fn the_same_user_signs_the_shared_one_in_again_another_gets_a_new_name() {
    let f = files();
    let kr: Arc<dyn SecretStore> = Arc::new(FakeStore::default());
    keep_shared(
        &f.app,
        &f.shared,
        &kr,
        &form("cloud"),
        &signed("alice"),
        None,
    )
    .await
    .unwrap();
    let mut again = signed("alice");
    again.secrets = vec![(None, "new-pw".into())];
    let n = keep_shared(&f.app, &f.shared, &kr, &form("cloud"), &again, None)
        .await
        .unwrap();
    assert_eq!(n, "nextcloud");
    assert_eq!(
        kr.get("spectra/nextcloud").await.unwrap().as_deref(),
        Some("new-pw")
    );
    let n = keep_shared(&f.app, &f.shared, &kr, &form("bob"), &signed("bob"), None)
        .await
        .unwrap();
    assert_eq!(n, "nextcloud-2");
    assert_eq!(shared::read(&f.shared).unwrap().accounts.len(), 2);
}

#[spectra_rt::test]
async fn a_taken_app_name_reaches_neither_the_keyring_nor_the_shared_file() {
    let f = files();
    store::edit(&f.app, |s| {
        s.add(Stored::using_shared("cloud", "nextcloud", "x"))
    })
    .unwrap()
    .unwrap();
    let kr: Arc<dyn SecretStore> = Arc::new(FakeStore::default());
    let add = Stored {
        name: "cloud".into(),
        kind: "nextcloud".into(),
        ..Default::default()
    };
    assert_eq!(
        keep_shared(
            &f.app,
            &f.shared,
            &kr,
            &form("cloud"),
            &signed("alice"),
            Some(add)
        )
        .await,
        Err("taken")
    );
    assert_eq!(kr.get("spectra/nextcloud").await.unwrap(), None);
    assert!(!f.shared.exists());
}

#[spectra_rt::test]
async fn use_shared_adds_an_account_with_no_sign_in() {
    let f = files();
    let add = Stored {
        name: "cloud".into(),
        kind: "nextcloud".into(),
        ..Default::default()
    };
    assert_eq!(
        use_shared(&f.app, &f.shared, add.clone(), "nextcloud"),
        Err("no_shared")
    );
    shared::edit(&f.shared, |s| {
        s.put(crate::Shared::new(
            "nextcloud",
            "nextcloud",
            "https://c.example",
            "alice",
        ))
    })
    .unwrap()
    .unwrap();
    use_shared(&f.app, &f.shared, add.clone(), "nextcloud").unwrap();
    assert_eq!(
        store::read(&f.app).unwrap().find("cloud").unwrap().shared(),
        Some("nextcloud")
    );
    assert_eq!(
        use_shared(&f.app, &f.shared, add, "nextcloud"),
        Err("taken")
    );
}
