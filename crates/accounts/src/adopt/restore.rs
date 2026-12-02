//! Accounts brought back from an earlier copy of the config. Adoption runs
//! once; when the config had already lost its accounts by then
//! (home-manager replaced the file with a store link first), it adopted
//! nothing. This looks once, where the app was used before, at the earlier
//! copies next to the config ([`super::earlier`]) and copies back:
//! - every account of the newest copies when the app has none at all
//!   (neither the config nor its file), or
//! - the accounts the app's file still has changes for (its `accounts`
//!   entries, e.g. music's libraries) but no account of that name.
//!
//! They become the app's own (`adopted`), their secrets where they were
//! (keyring keys go by the name). Never again after (`restored`), so an
//! account removed in the app stays removed.

use super::earlier::Earlier;
use crate::model::Declared;
use crate::store::{Store, Stored};

/// One account brought back and the copy it came from.
#[derive(Debug, PartialEq, Eq)]
pub struct Restored {
    pub name: String,
    pub file: String,
}

/// `None`: it ran before (nothing to save). `Some`: save the store (what
/// came back, maybe nothing).
pub fn restore(
    store: &mut Store,
    declared: &[Declared],
    earlier: &[Earlier],
    used_before: bool,
) -> Option<Vec<Restored>> {
    if store.restored {
        return None;
    }
    store.restored = true;
    let mut out = Vec::new();
    if !used_before {
        return Some(out);
    }
    let have = |s: &Store, n: &str| declared.iter().any(|d| d.name == n) || s.find(n).is_some();
    let none = declared.is_empty() && store.added.is_empty();
    let wanted: Vec<String> = store
        .accounts
        .keys()
        .filter(|n| !have(store, n))
        .cloned()
        .collect();
    for e in earlier {
        for d in &e.accounts {
            if have(store, &d.name) || !(none || wanted.contains(&d.name)) {
                continue;
            }
            let a = Stored {
                name: d.name.clone(),
                kind: d.kind.clone(),
                adopted: true,
                fields: d.fields.clone(),
            };
            if store.add(a).is_ok() {
                out.push(Restored {
                    name: d.name.clone(),
                    file: e.file.clone(),
                });
            }
        }
    }
    Some(out)
}

/// The log line for restored accounts (`None`: nothing came back).
pub fn log_line(app: &str, restored: &[Restored]) -> Option<String> {
    if restored.is_empty() {
        return None;
    }
    let mut files: Vec<&str> = restored.iter().map(|r| r.file.as_str()).collect();
    files.dedup();
    let names: Vec<&str> = restored.iter().map(|r| r.name.as_str()).collect();
    Some(format!(
        "{app}: brought back {} account(s) from {} into the app ({}); the config no longer had them (106). Their sign-ins are kept",
        restored.len(),
        files.join(", "),
        names.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(name: &str, kind: &str) -> Declared {
        let mut fields = crate::Fields::new();
        fields.insert("url".into(), format!("https://{name}.example").into());
        Declared {
            name: name.into(),
            kind: kind.into(),
            fields,
        }
    }

    fn earlier(file: &str, accounts: Vec<Declared>) -> Earlier {
        Earlier {
            file: file.into(),
            accounts,
        }
    }

    /// Adopted with nothing, changes for "books" left, the config without
    /// accounts.
    fn lost() -> Store {
        let mut s = Store {
            adopted: true,
            ..Default::default()
        };
        s.prefs_mut("books")
            .insert("libraries".into(), serde_json::json!([{"id": "x"}]));
        s
    }

    #[test]
    fn brings_back_every_account_when_none_is_left() {
        let mut s = lost();
        let e = [earlier(
            "music.toml.hm-backup",
            vec![d("navidrome", "subsonic"), d("books", "audiobookshelf")],
        )];
        let got = restore(&mut s, &[], &e, true).unwrap();
        let names: Vec<_> = got.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["navidrome", "books"]);
        assert!(s.restored);
        let b = s.find("books").unwrap();
        assert!(b.adopted);
        assert_eq!(b.kind, "audiobookshelf");
        assert_eq!(b.fields["url"], "https://books.example");
        assert!(s.accounts.contains_key("books"), "its changes stay");
        // Once only: removed in the app, it stays removed.
        s.remove("books");
        assert_eq!(restore(&mut s, &[], &e, true), None);
        assert!(s.find("books").is_none());
    }

    #[test]
    fn with_accounts_left_only_those_with_changes_come_back() {
        let mut s = lost();
        let e = [
            earlier("music.toml.hm-backup", vec![d("books", "audiobookshelf")]),
            earlier(
                "music.toml.bak",
                vec![d("old", "subsonic"), d("books", "x")],
            ),
        ];
        let got = restore(&mut s, &[d("navidrome", "subsonic")], &e, true).unwrap();
        assert_eq!(
            got,
            [Restored {
                name: "books".into(),
                file: "music.toml.hm-backup".into()
            }]
        );
        assert_eq!(
            s.find("books").unwrap().kind,
            "audiobookshelf",
            "newest wins"
        );
        assert!(s.find("old").is_none());
    }

    #[test]
    fn nothing_where_the_app_never_ran_or_nothing_is_missing() {
        let e = [earlier("x.bak", vec![d("a", "k")])];
        let mut s = Store::default();
        assert_eq!(restore(&mut s, &[], &e, false), Some(vec![]));
        assert!(s.restored && s.added.is_empty());
        let mut s = Store::default();
        assert_eq!(restore(&mut s, &[d("b", "k")], &e, true), Some(vec![]));
        assert!(s.added.is_empty());
    }

    #[test]
    fn the_log_line() {
        assert_eq!(log_line("music", &[]), None);
        let r = [
            Restored {
                name: "a".into(),
                file: "music.toml.hm-backup".into(),
            },
            Restored {
                name: "b".into(),
                file: "music.toml.hm-backup".into(),
            },
        ];
        let l = log_line("music", &r).unwrap();
        assert!(l.contains("2 account(s) from music.toml.hm-backup into the app (a, b)"));
    }
}
