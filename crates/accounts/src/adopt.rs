//! The one-time move into the app: accounts that so far lived only
//! in the config are copied into the app's file once, so the user may
//! remove them from the config later. The config itself is never written.
//!
//! It runs only where the app was used before (`used_before`: the app's
//! state holds data from an earlier run). A fresh install with declared
//! accounts adopts nothing: they stay managed by the config, and removing
//! them there removes them from the app. Either way the store is marked,
//! so it never runs again.

use crate::model::Declared;
use crate::store::{Store, Stored};

pub mod earlier;
pub mod restore;
mod start;
pub use earlier::Earlier;
pub use restore::{Restored, restore};
pub use start::at_start;

/// What adoption did.
#[derive(Debug, PartialEq, Eq)]
pub enum Adoption {
    /// It ran before: nothing changed, nothing to save.
    Done,
    /// It ran now (save the store): the names copied (maybe none).
    Ran(Vec<String>),
}

pub fn adopt(store: &mut Store, declared: &[Declared], used_before: bool) -> Adoption {
    if store.adopted {
        return Adoption::Done;
    }
    store.adopted = true;
    let mut names = Vec::new();
    if !used_before {
        return Adoption::Ran(names);
    }
    for d in declared {
        if store.find(&d.name).is_some() {
            continue;
        }
        let a = Stored {
            name: d.name.clone(),
            kind: d.kind.clone(),
            adopted: true,
            fields: d.fields.clone(),
        };
        if store.add(a).is_ok() {
            names.push(d.name.clone());
        }
    }
    Adoption::Ran(names)
}

/// The log line for adopted accounts (`None`: nothing adopted).
pub fn log_line(app: &str, names: &[String], config: &str) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    Some(format!(
        "{app}: moved {} account(s) from {config} into the app ({}); they keep working from there, and you may remove them from {config} (106)",
        names.len(),
        names.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::merge::merge;
    use crate::model::Source;

    fn declared(name: &str) -> Declared {
        let mut fields = crate::Fields::new();
        fields.insert("url".into(), format!("https://{name}").into());
        fields.insert("password_file".into(), "/run/secrets/pw".into());
        Declared {
            name: name.into(),
            kind: "subsonic".into(),
            fields,
        }
    }

    #[test]
    fn adopts_once_where_used_before() {
        let mut s = Store::default();
        let d = [declared("home"), declared("work")];
        assert_eq!(
            adopt(&mut s, &d, true),
            Adoption::Ran(vec!["home".into(), "work".into()])
        );
        assert!(s.adopted);
        let home = s.find("home").unwrap();
        assert!(home.adopted);
        // References to secrets go along; secrets never were in the config.
        assert_eq!(home.fields["password_file"], "/run/secrets/pw");
        // Never again, even with a new config account.
        let d2 = [declared("home"), declared("new")];
        assert_eq!(adopt(&mut s, &d2, true), Adoption::Done);
        assert!(s.find("new").is_none());
        // Still managed by the config while it declares them…
        let m = merge(&d2, &s);
        let src: Vec<_> = m.iter().map(|a| (a.name.as_str(), a.source)).collect();
        assert_eq!(
            src,
            [
                ("home", Source::Config),
                ("new", Source::Config),
                ("work", Source::App)
            ]
        );
        // …and the adopted ones stay once it no longer does.
        let m = merge(&[], &s);
        assert_eq!(m.len(), 2);
        assert!(m.iter().all(|a| a.source == Source::App));
    }

    #[test]
    fn a_fresh_install_adopts_nothing_but_is_marked() {
        let mut s = Store::default();
        assert_eq!(
            adopt(&mut s, &[declared("home")], false),
            Adoption::Ran(vec![])
        );
        assert!(s.adopted && s.added.is_empty());
        assert_eq!(adopt(&mut s, &[declared("home")], true), Adoption::Done);
    }

    #[test]
    fn an_app_account_of_that_name_is_kept() {
        let mut s = Store::default();
        s.add(Stored {
            name: "home".into(),
            kind: "subsonic".into(),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(
            adopt(&mut s, &[declared("home")], true),
            Adoption::Ran(vec![])
        );
        assert!(!s.find("home").unwrap().adopted);
    }

    #[test]
    fn the_log_line() {
        assert_eq!(log_line("music", &[], "music.toml"), None);
        let l = log_line("music", &["home".into()], "music.toml").unwrap();
        assert!(l.contains("home") && l.contains("remove them from music.toml"));
    }
}
