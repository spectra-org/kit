use serde_json::json;

use super::*;
use crate::model::Declared;

fn alice() -> Shared {
    Shared::new(
        "nextcloud",
        "nextcloud",
        "https://cloud.example.org",
        "alice",
    )
}

fn declared(fields: serde_json::Value) -> Declared {
    Declared {
        name: "nextcloud".into(),
        kind: "nextcloud".into(),
        fields: fields.as_object().cloned().unwrap(),
    }
}

#[test]
fn the_file_holds_server_user_name_and_keyring_ref_never_a_secret() {
    let mut f = SharedFile::default();
    let mut a = alice();
    a.display_name = "Alice Example".into();
    f.put(a).unwrap();
    let v = serde_json::to_value(&f).unwrap();
    assert_eq!(
        v,
        json!({"version": 1, "accounts": [{
            "name": "nextcloud", "kind": "nextcloud",
            "url": "https://cloud.example.org", "user": "alice",
            "display_name": "Alice Example", "secret": "spectra/nextcloud"}]})
    );
}

#[test]
fn reads_writes_and_keeps_unknown_keys() {
    let dir = tempfile::tempdir().unwrap();
    let p = path(dir.path());
    assert_eq!(p, dir.path().join("spectra/accounts.json"));
    assert_eq!(beside(&dir.path().join("spectra/calendar")), p);
    // Missing: empty.
    assert!(read(&p).unwrap().accounts.is_empty());
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(
        &p,
        r#"{"version":1,"accounts":[{"name":"nextcloud","kind":"nextcloud",
            "url":"https://c.example","user":"bob","secret":"spectra/nextcloud",
            "push":true}]}"#,
    )
    .unwrap();
    let f = read(&p).unwrap();
    assert_eq!(f.find("nextcloud").unwrap().user, "bob");
    assert_eq!(f.first("nextcloud").unwrap().extra["push"], true);
    edit(&p, |f| {
        f.find_mut("nextcloud").unwrap().display_name = "Bob".into()
    })
    .unwrap();
    let again: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    assert_eq!(again["accounts"][0]["push"], true);
    assert_eq!(again["accounts"][0]["display_name"], "Bob");
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::metadata(&p).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn a_newer_version_is_refused_not_misread() {
    let dir = tempfile::tempdir().unwrap();
    let p = path(dir.path());
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, r#"{"version":2,"accounts":[]}"#).unwrap();
    assert!(read(&p).unwrap_err().contains("version 2"));
    // Nor overwritten by an edit.
    assert!(edit(&p, |_| ()).is_err());
    assert!(
        std::fs::read_to_string(&p)
            .unwrap()
            .contains("\"version\":2")
    );
}

#[test]
fn put_replaces_by_name_and_checks_it() {
    let mut f = SharedFile::default();
    f.put(alice()).unwrap();
    let mut b = alice();
    b.user = "alice2".into();
    f.put(b).unwrap();
    assert_eq!(f.accounts.len(), 1);
    assert_eq!(f.find("nextcloud").unwrap().user, "alice2");
    assert_eq!(
        f.put(Shared::new("a b", "nextcloud", "https://x", "u")),
        Err("bad_name")
    );
    assert_eq!(f.free_name("nextcloud"), "nextcloud-2");
    assert_eq!(SharedFile::default().free_name("nextcloud"), "nextcloud");
}

#[test]
fn config_declares_it_locked_and_the_app_cannot_remove_it() {
    let mut f = SharedFile::default();
    let changed = f.declare(
        &[declared(json!({
            "url": "https://cloud.example.org",
            "user": "alice",
            "password_file": "/run/secrets/nc"
        }))],
        "nextcloud.toml",
    );
    assert!(changed);
    let a = f.find("nextcloud").unwrap();
    assert!(a.managed());
    assert_eq!(a.managed_by, "nextcloud.toml");
    assert_eq!(
        a.password_file.as_deref(),
        Some(Path::new("/run/secrets/nc"))
    );
    assert!(a.locked.contains(&"url".to_string()));
    assert_eq!(f.remove("nextcloud"), Err("in_config"));
    // A sign-in learns the display name; the locked fields stay.
    let mut b = alice();
    b.url = "https://evil.example".into();
    b.display_name = "Alice".into();
    f.put(b).unwrap();
    let a = f.find("nextcloud").unwrap();
    assert_eq!(a.url, "https://cloud.example.org");
    assert_eq!(a.display_name, "Alice");
    // The same again: no change.
    assert!(!f.declare(
        &[declared(json!({
            "url": "https://cloud.example.org",
            "user": "alice",
            "password_file": "/run/secrets/nc"
        }))],
        "nextcloud.toml"
    ));
    // Gone from the config: gone from the file; an app one stays.
    f.put(Shared::new("other", "nextcloud", "https://o.example", "o"))
        .unwrap();
    assert!(f.declare(&[], "nextcloud.toml"));
    assert!(f.find("nextcloud").is_none());
    assert!(f.find("other").is_some());
    assert_eq!(f.remove("other"), Ok(true));
    assert_eq!(f.remove("other"), Ok(false));
}

#[test]
fn server_and_username_are_accepted_in_config() {
    let mut f = SharedFile::default();
    f.declare(
        &[declared(
            json!({"server": "https://cloud.example.org/", "username": "alice"}),
        )],
        "nextcloud.toml",
    );
    let a = f.find("nextcloud").unwrap();
    assert_eq!(a.url, "https://cloud.example.org");
    assert_eq!(a.user, "alice");
    assert_eq!(a.secret, "spectra/nextcloud");
}

#[test]
fn which_apps_use_it() {
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path();
    let cal = state.join("spectra/calendar").join(crate::store::FILE);
    crate::store::edit(&cal, |s| {
        s.add(crate::store::Stored::using_shared(
            "cloud",
            "nextcloud",
            "nextcloud",
        ))
    })
    .unwrap()
    .unwrap();
    let music = state.join("spectra/music").join(crate::store::FILE);
    crate::store::edit(&music, |s| {
        s.add(crate::store::Stored {
            name: "home".into(),
            kind: "subsonic".into(),
            ..Default::default()
        })
    })
    .unwrap()
    .unwrap();
    assert_eq!(
        used_by(state, "nextcloud", &["calendar", "music", "files"]),
        ["calendar"]
    );
}
