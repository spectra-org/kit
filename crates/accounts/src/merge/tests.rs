use serde_json::json;

use super::*;
use crate::model::Fields;
use crate::store::Stored;

fn fields(v: serde_json::Value) -> Fields {
    v.as_object().unwrap().clone()
}

fn declared(name: &str, v: serde_json::Value) -> Declared {
    Declared {
        name: name.into(),
        kind: "caldav".into(),
        fields: fields(v),
    }
}

fn stored(name: &str, v: serde_json::Value, adopted: bool) -> Stored {
    Stored {
        name: name.into(),
        kind: "caldav".into(),
        adopted,
        fields: fields(v),
    }
}

#[test]
fn config_accounts_first_locked_then_the_apps() {
    let mut s = Store::default();
    s.add(stored("mine", json!({"url": "https://mine"}), false))
        .unwrap();
    let d = [declared(
        "work",
        json!({"url": "https://work", "username": "me"}),
    )];
    let m = merge(&d, &s);
    assert_eq!(
        m.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(),
        ["work", "mine"]
    );
    assert_eq!(m[0].source, Source::Config);
    assert!(m[0].managed());
    assert!(m[0].is_locked("url") && m[0].is_locked("username") && m[0].is_locked("name"));
    assert!(!m[0].is_locked("web_url"));
    assert_eq!(m[1].source, Source::App);
    assert!(m[1].locked.is_empty());
}

#[test]
fn the_config_wins_over_its_app_twin_field_by_field() {
    let mut s = Store::default();
    s.add(stored(
        "work",
        json!({"url": "https://old", "username": "me", "web_url": "https://web"}),
        true,
    ))
    .unwrap();
    let d = [declared("work", json!({"url": "https://new"}))];
    let m = merge(&d, &s);
    assert_eq!(m.len(), 1, "one account, not two");
    assert_eq!(m[0].str("url"), Some("https://new"));
    assert_eq!(
        m[0].str("username"),
        Some("me"),
        "the app's where the config is silent"
    );
    assert_eq!(m[0].str("web_url"), Some("https://web"));
    assert!(m[0].adopted && m[0].managed());
    assert!(!m[0].is_locked("username"));
}

#[test]
fn removed_from_the_config_an_adopted_account_stays_an_app_one() {
    let mut s = Store::default();
    s.add(stored("work", json!({"url": "https://work"}), true))
        .unwrap();
    let m = merge(&[], &s);
    assert_eq!(m.len(), 1);
    assert_eq!(m[0].source, Source::App);
    assert!(m[0].adopted);
    assert!(m[0].locked.is_empty(), "nothing locked any more");
}

#[test]
fn removed_from_the_config_a_declared_only_account_leaves_the_app() {
    let s = Store::default();
    let d = [declared("work", json!({"url": "https://work"}))];
    assert_eq!(merge(&d, &s).len(), 1);
    assert!(merge(&[], &s).is_empty());
}

#[test]
fn prefs_follow_the_account() {
    let mut s = Store::default();
    s.prefs_mut("work").insert("enabled".into(), false.into());
    let d = [declared("work", json!({}))];
    assert_eq!(merge(&d, &s)[0].prefs["enabled"], false);
}

#[test]
fn stored_nulls_are_dropped() {
    let mut s = Store::default();
    s.add(stored(
        "a",
        json!({"url": "https://a", "username": null}),
        false,
    ))
    .unwrap();
    let m = merge(&[], &s);
    assert!(!m[0].fields.contains_key("username"));
}
