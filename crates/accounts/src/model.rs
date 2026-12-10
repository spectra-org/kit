//! What an account is to the kit: a name, a kind and the kind's fields (an
//! app's own shape, kept as JSON), where it comes from, which fields the
//! config locks, and whether it can sign in.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// An account's fields by name (`url`, `username`, `proxy_auth`, …): the
/// app's own account shape as JSON. Never secrets.
pub type Fields = serde_json::Map<String, Value>;

/// The field of an app account that names the shared account it uses
/// ([`crate::shared`]); absent: its own login.
pub const SHARED: &str = "shared";

/// Where an account comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// Declared in the config: managed by it, its fields locked.
    Config,
    /// Added in the app (or by its CLI login, or adopted from the config).
    App,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Config => "config",
            Self::App => "app",
        }
    }
}

/// Whether an account can sign in without asking.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Login {
    /// A secret is there (a file, a command or the keyring).
    Ok,
    /// Nothing yet: "Sign in needed" (a fresh install of a config account).
    Needed,
    /// The server refused what is stored: "Sign in again".
    Expired,
}

impl Login {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Needed => "needed",
            Self::Expired => "expired",
        }
    }
}

/// An account as the config declares it (an app turns its own config
/// entries into these, e.g. with `serde_json::to_value`).
#[derive(Clone, Debug, PartialEq)]
pub struct Declared {
    pub name: String,
    pub kind: String,
    /// What the config sets; every one of them is locked in the app.
    pub fields: Fields,
}

impl Declared {
    /// From any serializable config entry with a `name` (and `kind`, else
    /// `default_kind`); `None` when it is not an object with a name.
    pub fn from_entry<T: Serialize>(entry: &T, default_kind: &str) -> Option<Self> {
        let Value::Object(mut fields) = serde_json::to_value(entry).ok()? else {
            return None;
        };
        let name = fields.remove("name")?.as_str()?.to_string();
        let kind = match fields.remove("kind") {
            Some(Value::String(k)) => k,
            _ => default_kind.to_string(),
        };
        // Unset options say nothing: they lock nothing.
        fields.retain(|_, v| !v.is_null());
        Some(Self { name, kind, fields })
    }
}

/// One account after the merge: what the app lists and uses.
#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub name: String,
    pub kind: String,
    /// The app's fields, the config's winning where it sets them.
    pub fields: Fields,
    pub source: Source,
    /// The fields the config sets (read-only in the app; `name` and `kind`
    /// with them). Empty for an app account.
    pub locked: Vec<String>,
    /// Copied into the app from the config once: stays when the
    /// config drops it.
    pub adopted: bool,
    /// What the app changed about it (an app's own toggles, e.g. music's
    /// `enabled`, `auto_sync`, `libraries`).
    pub prefs: Fields,
}

impl Account {
    /// Managed by the config (shown with a lock).
    pub fn managed(&self) -> bool {
        self.source == Source::Config
    }

    pub fn is_locked(&self, field: &str) -> bool {
        self.locked.iter().any(|f| f == field)
    }

    /// The shared account it uses ([`crate::shared`]), if any: its server,
    /// user and secret come from there.
    pub fn shared(&self) -> Option<&str> {
        self.str(SHARED)
    }

    /// A field as text.
    pub fn str(&self, field: &str) -> Option<&str> {
        self.fields.get(field).and_then(Value::as_str)
    }

    /// The account as the app's own type (its fields with `name` and
    /// `kind`), e.g. music's `config::Account`.
    pub fn to<T: DeserializeOwned>(&self) -> Result<T, serde_json::Error> {
        let mut m = self.fields.clone();
        m.insert("name".into(), Value::String(self.name.clone()));
        m.insert("kind".into(), Value::String(self.kind.clone()));
        serde_json::from_value(Value::Object(m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Serialize, Deserialize, Debug, PartialEq)]
    struct Entry {
        name: String,
        kind: Option<String>,
        url: String,
        username: Option<String>,
    }

    #[test]
    fn a_config_entry_declares_what_it_sets() {
        let e = Entry {
            name: "home".into(),
            kind: None,
            url: "https://x".into(),
            username: None,
        };
        let d = Declared::from_entry(&e, "subsonic").unwrap();
        assert_eq!(d.name, "home");
        assert_eq!(d.kind, "subsonic");
        assert_eq!(d.fields.keys().collect::<Vec<_>>(), ["url"]);
    }

    #[test]
    fn an_account_turns_back_into_the_apps_type() {
        let mut fields = Fields::new();
        fields.insert("url".into(), "https://x".into());
        let a = Account {
            name: "home".into(),
            kind: "caldav".into(),
            fields,
            source: Source::App,
            locked: vec![],
            adopted: false,
            prefs: Fields::new(),
        };
        let e: Entry = a.to().unwrap();
        assert_eq!(e.kind.as_deref(), Some("caldav"));
        assert_eq!(e.url, "https://x");
    }
}
