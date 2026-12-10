use std::os::unix::fs::PermissionsExt;

use super::*;

/// A music accounts.json from before the kit, as the app wrote it.
const MUSIC_100: &str = r#"{
  "version": 1,
  "accounts": {
    "home": {"enabled": false, "auto_sync": null, "libraries": []},
    "books": {"enabled": null, "auto_sync": false,
              "libraries": [{"id": "lib1", "name": "Podcasts", "mode": "hidden"}]}
  },
  "added": [
    {"name": "books", "kind": "audiobookshelf", "url": "https://abs.example.net",
     "username": null, "proxy_auth": true, "proxy_username": "me", "proxy_same": false}
  ]
}"#;

#[test]
fn musics_file_of_100_reads_and_writes_unchanged() {
    let s: Store = serde_json::from_str(MUSIC_100).unwrap();
    assert!(!s.adopted);
    let b = s.find("books").unwrap();
    assert_eq!(b.kind, "audiobookshelf");
    assert_eq!(b.fields["proxy_username"], "me");
    assert_eq!(b.fields["username"], serde_json::Value::Null);
    assert_eq!(s.accounts["home"]["enabled"], false);
    // Written again: the same JSON (no `adopted` while false).
    let back: serde_json::Value = serde_json::to_value(&s).unwrap();
    let want: serde_json::Value = serde_json::from_str(MUSIC_100).unwrap();
    assert_eq!(back, want);
}

#[test]
fn add_remove_and_names() {
    let mut s = Store::default();
    let a = Stored {
        name: "work".into(),
        kind: "caldav".into(),
        ..Default::default()
    };
    s.add(a.clone()).unwrap();
    assert_eq!(s.add(a.clone()), Err("taken"));
    let mut bad = a.clone();
    bad.name = "a b".into();
    assert_eq!(s.add(bad), Err("bad_name"));
    s.prefs_mut("work").insert("enabled".into(), false.into());
    assert!(s.remove("work"));
    assert!(s.accounts.is_empty(), "its changes go with it");
    assert!(!s.remove("work"));
    assert!(valid_name("my-server_2.lan"));
    assert!(!valid_name(&"x".repeat(65)));
}

#[test]
fn saved_atomically_private_and_watched() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("music").join(FILE);
    let mut w = Watch::new(&p);
    assert!(!w.changed());
    assert_eq!(read(&p).unwrap(), Store::default(), "missing: empty");
    let mut s = Store::default();
    s.add(Stored {
        name: "a".into(),
        kind: "subsonic".into(),
        ..Default::default()
    })
    .unwrap();
    save(&p, &s).unwrap();
    let mode = std::fs::metadata(&p).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    assert!(!p.with_extension("json.tmp").exists());
    assert!(w.changed());
    assert!(!w.changed(), "once per change");
    assert_eq!(read(&p).unwrap(), s);
    edit(&p, |s| s.remove("a")).unwrap();
    assert!(w.changed());
    w.mark();
    assert!(!w.changed());
}

#[test]
fn a_broken_file_is_an_error_not_an_empty_store() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join(FILE);
    std::fs::write(&p, "{not json").unwrap();
    assert!(read(&p).is_err());
    assert!(edit(&p, |_| ()).is_err(), "never overwritten blind");
    assert_eq!(load(&p, "test"), Store::default());
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "{not json");
}

#[test]
fn update_and_tidy() {
    let mut s = Store::default();
    s.add(Stored {
        name: "a".into(),
        kind: "k".into(),
        ..Default::default()
    })
    .unwrap();
    let mut f = Fields::new();
    f.insert("username".into(), "me".into());
    assert!(s.update("a", f.clone()));
    assert!(!s.update("b", f));
    assert_eq!(s.find("a").unwrap().fields["username"], "me");
    s.prefs_mut("a");
    s.tidy();
    assert!(s.accounts.is_empty());
}

#[test]
fn an_account_using_the_shared_one_names_it_and_old_ones_none() {
    let s: Store = serde_json::from_str(MUSIC_100).unwrap();
    assert_eq!(s.find("books").unwrap().shared(), None);
    let a = Stored::using_shared("cloud", "nextcloud", "nextcloud");
    assert_eq!(a.shared(), Some("nextcloud"));
    let v = serde_json::to_value(&a).unwrap();
    assert_eq!(
        v,
        serde_json::json!({"name": "cloud", "kind": "nextcloud", "shared": "nextcloud"})
    );
}
