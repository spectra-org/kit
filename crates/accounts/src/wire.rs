//! The shapes every app's protocol shares for its accounts (106), so one
//! QML kit shows them: `state.<app>.accounts[]` ([`AccountView`], an app
//! adds its own keys beside these), the running sign-in
//! (`state.<app>.signin`, [`SignInView`]) and the connection test
//! (`state.<app>.check`, [`CheckView`]). Never a secret.
//!
//! The actions on an app's socket (each answered `<app>_done`): `account_add`
//! (`form`), `account_test` (`form` or `account`), `account_login`
//! (`account`, `form`), `account_answer` (`code`, `secret` + `field`,
//! `address` to paste, or `choice`), `account_cancel`, `account_logout` (`account`),
//! `account_remove` (`account`; app accounts only, else `in_config`).
//!
//! Shared accounts ([`crate::shared`]): `account_add` with `form.shared`
//! (a shared account's name) adds an account that uses it, no sign-in;
//! with `form.share` true a sign-in also becomes the shared account the
//! other apps can use. `account_remove` of such an account removes it from
//! the app only; the shared one stays signed in.

use serde::{Deserialize, Serialize};

use crate::model::{Account, Fields, Login};

/// One account as every app's accounts page shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AccountView {
    pub name: String,
    pub kind: String,
    /// The server's address (never a user or a secret) and its host.
    pub url: String,
    pub host: String,
    /// `config` or `app`.
    pub source: String,
    /// Fields the config sets (read-only, with a lock).
    pub locked: Vec<String>,
    /// The config file that manages it ("music.toml"), for the lock's words.
    pub managed_by: String,
    /// `ok`, `needed` ("Sign in needed") or `expired`.
    pub login: String,
    /// `connecting`, `ok`, `offline`, `error` or `off`.
    pub status: String,
    /// With `error`: a kind.
    pub error: Option<String>,
    /// How it signs in: `password`, `token`, `browser`, `device`, `file`
    /// (a password file or command: the app can't sign it in or out),
    /// `shared` (through the shared account it uses).
    pub auth: String,
    /// The shared account it uses ([`crate::shared`]); empty: its own login.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub shared: String,
}

impl AccountView {
    /// The parts the merge knows; the app fills `status`, `error`, `auth`.
    pub fn of(a: &Account, managed_by: &str, login: Login) -> Self {
        let url = a.str("url").unwrap_or_default().to_string();
        Self {
            host: host(&url),
            url,
            name: a.name.clone(),
            kind: a.kind.clone(),
            source: a.source.as_str().into(),
            locked: if a.managed() {
                a.locked.clone()
            } else {
                Vec::new()
            },
            managed_by: if a.managed() {
                managed_by.into()
            } else {
                String::new()
            },
            login: login.as_str().into(),
            shared: a.shared().unwrap_or_default().into(),
            ..Default::default()
        }
    }
}

/// An address's host (no scheme, user, port or path).
pub fn host(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let rest = rest.split(['/', '?', '#']).next().unwrap_or("");
    let rest = rest.rsplit_once('@').map_or(rest, |(_, h)| h);
    if let Some(v6) = rest.strip_prefix('[') {
        return v6.split(']').next().unwrap_or("").to_string();
    }
    rest.split(':').next().unwrap_or("").to_string()
}

/// A running sign-in (`state.<app>.signin`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SignInView {
    /// The account (a new one: its new name).
    pub account: String,
    /// `checking`, `browser`, `device`, `code`, `choose`, `secret`, `done`,
    /// `error`.
    pub step: String,
    /// `browser` and `device`: the address to open.
    pub url: Option<String>,
    /// `browser`: where it comes back (shown as a hint).
    pub redirect: Option<String>,
    /// `browser`: the user may paste the address it ends on.
    pub paste: bool,
    /// `device`: the code to type there.
    pub code: Option<String>,
    /// `code`: the second factor's kind (`totp`, `email`, …) and a hint.
    pub code_kind: Option<String>,
    pub hint: Option<String>,
    /// `choose`: the options (`field` says what is picked: `factor`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<String>,
    /// `secret`: which one and its label.
    pub field: Option<String>,
    pub label: Option<String>,
    /// `error`: a kind.
    pub error: Option<String>,
    /// `done`: what answered.
    pub server: Option<String>,
}

#[cfg(feature = "runtime")]
impl SignInView {
    /// The view after `s` (the account stays).
    pub fn apply(&mut self, s: &crate::flow::Step) {
        use crate::flow::Step;
        let account = std::mem::take(&mut self.account);
        *self = Self {
            account,
            ..Default::default()
        };
        match s {
            Step::Checking => self.step = "checking".into(),
            Step::Browser {
                url,
                redirect,
                paste,
            } => {
                self.step = "browser".into();
                self.url = Some(url.clone());
                self.redirect = redirect.clone();
                self.paste = *paste;
            }
            Step::Device { url, code } => {
                self.step = "device".into();
                self.url = Some(url.clone());
                self.code = code.clone();
            }
            Step::Code { kind, hint } => {
                self.step = "code".into();
                self.code_kind = Some(kind.clone());
                self.hint = Some(hint.clone());
            }
            Step::Choose { what, options } => {
                self.step = "choose".into();
                self.field = Some(what.clone());
                self.options = options.clone();
            }
            Step::Secret { field, label } => {
                self.step = "secret".into();
                self.field = Some(field.clone());
                self.label = Some(label.clone());
            }
            Step::Done { server } => {
                self.step = "done".into();
                self.server = server.clone();
            }
            Step::Error { kind } => {
                self.step = "error".into();
                self.error = Some(kind.clone());
            }
        }
    }
}

/// A connection test (`state.<app>.check`): nothing is saved by it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CheckView {
    /// The form's name or the account tested.
    pub account: String,
    /// `checking` or `done`.
    pub step: String,
    pub ok: bool,
    /// With `ok`: something to know (`unchecked`: no credentials given).
    pub warn: Option<String>,
    /// What answered ("Nextcloud 30.0.2", "Home Assistant 2026.11").
    pub server: Option<String>,
    pub latency_ms: Option<u64>,
    /// Without `ok`: a [`crate::check`] problem kind.
    pub problem: Option<String>,
    /// A kind's own extras (`open_subsonic`, `openid`, `login_flow`).
    pub details: Fields,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Source;

    #[test]
    fn hosts() {
        assert_eq!(
            host("https://cloud.example.net/remote.php/dav"),
            "cloud.example.net"
        );
        assert_eq!(host("http://user@127.0.0.1:5232/"), "127.0.0.1");
        assert_eq!(host("https://[::1]:8123"), "::1");
        assert_eq!(host(""), "");
    }

    #[test]
    fn a_config_account_carries_its_lock_an_app_one_none() {
        let mut fields = Fields::new();
        fields.insert("url".into(), "https://ha.lan:8123".into());
        let mut a = Account {
            name: "home".into(),
            kind: "homeassistant".into(),
            fields,
            source: Source::Config,
            locked: vec!["name".into(), "url".into()],
            adopted: false,
            prefs: Fields::new(),
        };
        let v = AccountView::of(&a, "home.toml", Login::Needed);
        assert_eq!(v.host, "ha.lan");
        assert_eq!(v.locked, ["name", "url"]);
        assert_eq!(v.managed_by, "home.toml");
        assert_eq!(v.login, "needed");
        a.source = Source::App;
        let v = AccountView::of(&a, "home.toml", Login::Ok);
        assert!(v.locked.is_empty() && v.managed_by.is_empty());
        assert_eq!(v.source, "app");
        assert_eq!(v.shared, "");
        a.fields.insert("shared".into(), "nextcloud".into());
        assert_eq!(
            AccountView::of(&a, "home.toml", Login::Ok).shared,
            "nextcloud"
        );
    }
}
