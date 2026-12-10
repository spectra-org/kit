//! Signing in, as a port (106). Every app's add-account wizard runs the
//! same steps: the fields → Test connection ([`crate::check`]) → the
//! sign-in → done. A kind's [`LoginFlow`] does the sign-in and talks to
//! the user through [`Io`]: it shows a [`Step`] (open this address, enter
//! this code, type the code from your authenticator, type your master
//! password) and waits for an [`Input`] (a pasted address, a code, a
//! secret, Cancel). Adapters: music's Subsonic password and Audiobookshelf
//! browser login, Nextcloud's Login Flow v2 ([`login_v2`], here: every app
//! runs the same one), calendar's CalDAV password,
//! home's Home Assistant browser login and token, the vault's Bitwarden
//! login (2FA) and unlock.
//!
//! [`run::start`] runs one on a thread of its own; [`run::keep`] puts what
//! it brought back into the keyring and the app's accounts file.

use std::collections::BTreeMap;
use std::fmt;

use spectra_rt::BoxFuture;
use spectra_rt::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

use crate::model::Fields;

pub mod login_v2;
pub mod run;
pub mod share;

/// How an account signs in; a kind offers some.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// A user and password checked with the server (Subsonic, CalDAV).
    Password,
    /// A pasted token or API key (Audiobookshelf, Home Assistant).
    Token,
    /// The browser (OpenID Connect, OAuth): back on a loopback address, by
    /// the app's link handler, or as a pasted address.
    Browser,
    /// A login flow the server polls (Nextcloud Login Flow v2) or a device
    /// code to type in elsewhere.
    Device,
}

impl Method {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Password => "password",
            Self::Token => "token",
            Self::Browser => "browser",
            Self::Device => "device",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "password" => Self::Password,
            "token" => Self::Token,
            "browser" => Self::Browser,
            "device" => Self::Device,
            _ => return None,
        })
    }
}

/// What the sign-in is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Purpose {
    /// A new account, or one signing in (again): secrets to the keyring.
    #[default]
    Login,
    /// The account is there and signed in; only unlock it for this session
    /// (the vault's master password): nothing is stored.
    Unlock,
}

/// What the wizard sends: the kind, the name, the fields (address, user…)
/// and the secrets typed (password, token). `Debug` leaves out every value.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Form {
    pub kind: String,
    pub name: String,
    pub method: Option<Method>,
    pub purpose: Purpose,
    pub fields: BTreeMap<String, String>,
    pub secrets: BTreeMap<String, String>,
}

impl Form {
    pub fn field(&self, k: &str) -> Option<&str> {
        self.fields
            .get(k)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
    }

    pub fn secret(&self, k: &str) -> Option<&str> {
        self.secrets
            .get(k)
            .map(String::as_str)
            .filter(|s| !s.is_empty())
    }
}

impl fmt::Debug for Form {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Form")
            .field("kind", &self.kind)
            .field("name", &self.name)
            .field("method", &self.method)
            .field("purpose", &self.purpose)
            .field("fields", &self.fields.keys().collect::<Vec<_>>())
            .field("secrets", &self.secrets.keys().collect::<Vec<_>>())
            .finish()
    }
}

/// What the user sees while a sign-in runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// Talking to the server.
    Checking,
    /// Finish in the browser at `url`. `redirect`: where it comes back (a
    /// hint to show, e.g. the address the server must allow); `paste`: the
    /// user may paste the address the browser ends on.
    Browser {
        url: String,
        redirect: Option<String>,
        paste: bool,
    },
    /// Type `code` at `url` (a device flow), or just approve there.
    Device {
        url: String,
        code: Option<String>,
    },
    /// A second factor: `kind` (`totp`, `email`, `sms`, `webauthn`, …) and
    /// a hint ("sent to j…@example.net").
    Code {
        kind: String,
        hint: String,
    },
    /// Pick one of `options` (`what`: `factor` when the server offers
    /// several second factors, e.g. `authenticator`, `email`); answered
    /// with [`Input::Choose`].
    Choose {
        what: String,
        options: Vec<String>,
    },
    /// A secret the form did not have (the vault's master password on
    /// unlock); `field` names it.
    Secret {
        field: String,
        label: String,
    },
    Done {
        server: Option<String>,
    },
    Error {
        kind: String,
    },
}

/// What the user answers.
#[derive(Clone, PartialEq, Eq)]
pub enum Input {
    /// The address the browser ended on.
    Paste(String),
    Code(String),
    Secret {
        field: String,
        value: String,
    },
    /// One of a [`Step::Choose`]'s options, or an action a step offers
    /// (the vault's code step: `send` emails the code again).
    Choose(String),
    Cancel,
}

impl fmt::Debug for Input {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Paste(_) => "Paste(…)",
            Self::Code(_) => "Code(…)",
            Self::Secret { .. } => "Secret(…)",
            Self::Choose(_) => "Choose(…)",
            Self::Cancel => "Cancel",
        })
    }
}

/// What a sign-in brings back.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct SignedIn {
    /// For the keyring: `(part, secret)`, `None` the main key.
    pub secrets: Vec<(Option<String>, String)>,
    /// Fields learned on the way (the user name a login flow returns, the
    /// server's real address); kept with the account.
    pub fields: Fields,
    /// What answered ("Nextcloud 30.0.2").
    pub server: Option<String>,
}

impl fmt::Debug for SignedIn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignedIn")
            .field("secrets", &self.secrets.len())
            .field("fields", &self.fields.keys().collect::<Vec<_>>())
            .field("server", &self.server)
            .finish()
    }
}

/// Why a sign-in failed: a kind the app words (`auth`, `network`, `tls`,
/// `timed_out`, `denied`, `cancelled`, `code`, …), never server text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlowError(pub &'static str);

impl FlowError {
    pub const CANCELLED: Self = Self("cancelled");
}

impl fmt::Display for FlowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

/// The user's side of a running sign-in.
pub struct Io {
    show: Box<dyn Fn(Step) + Send + Sync>,
    input: UnboundedReceiver<Input>,
}

impl Io {
    /// An `Io` showing steps with `show`, and where its answers go.
    pub fn new(show: impl Fn(Step) + Send + Sync + 'static) -> (Self, UnboundedSender<Input>) {
        let (tx, rx) = unbounded_channel();
        (
            Self {
                show: Box::new(show),
                input: rx,
            },
            tx,
        )
    }

    pub fn show(&self, s: Step) {
        (self.show)(s)
    }

    /// The next answer; Cancel (or the app gone) is an error.
    pub async fn next(&mut self) -> Result<Input, FlowError> {
        match self.input.recv().await {
            None | Some(Input::Cancel) => Err(FlowError::CANCELLED),
            Some(i) => Ok(i),
        }
    }

    /// Asks for a second factor and waits for it.
    pub async fn code(&mut self, kind: &str, hint: &str) -> Result<String, FlowError> {
        self.show(Step::Code {
            kind: kind.into(),
            hint: hint.into(),
        });
        loop {
            if let Input::Code(c) = self.next().await? {
                self.show(Step::Checking);
                return Ok(c.trim().to_string());
            }
        }
    }

    /// Asks for a secret the form lacks and waits for it.
    pub async fn secret(&mut self, field: &str, label: &str) -> Result<String, FlowError> {
        self.show(Step::Secret {
            field: field.into(),
            label: label.into(),
        });
        loop {
            if let Input::Secret { field: f, value } = self.next().await?
                && f == field
            {
                self.show(Step::Checking);
                return Ok(value);
            }
        }
    }

    /// Asks to pick one of `options` and waits for one of them.
    pub async fn choose(&mut self, what: &str, options: &[&str]) -> Result<String, FlowError> {
        self.show(Step::Choose {
            what: what.into(),
            options: options.iter().map(|o| o.to_string()).collect(),
        });
        loop {
            if let Input::Choose(c) = self.next().await?
                && options.contains(&c.as_str())
            {
                return Ok(c);
            }
        }
    }

    /// Waits for a pasted address (a browser flow's fallback).
    pub async fn pasted(&mut self) -> Result<String, FlowError> {
        loop {
            if let Input::Paste(u) = self.next().await? {
                return Ok(u.trim().to_string());
            }
        }
    }
}

/// A kind's sign-in.
pub trait LoginFlow: Send + Sync {
    /// The ways this kind signs in, the default first.
    fn methods(&self) -> Vec<Method>;

    /// Signs in with the form, asking through `io` what it lacks.
    fn run<'a>(&'a self, form: Form, io: &'a mut Io) -> BoxFuture<'a, Result<SignedIn, FlowError>>;
}

#[cfg(test)]
mod tests;
