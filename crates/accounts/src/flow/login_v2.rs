//! Nextcloud's Login Flow v2, the one every app runs: [`begin`] asks the
//! server for a login page, [`poll`] asks once whether the user approved it
//! there, [`wait`] polls (every 3 s, 20 min at most), and [`LoginV2`] is
//! the [`LoginFlow`] an app's accounts page runs. Brings back the login
//! name and a new app password, never anything else from the server.
//!
//! Never opens a browser: the login page comes back as [`Started::login`]
//! (and the flow's [`Step::Browser`]); the UI opens it only when the user
//! pressed Continue or "Open the page again", a CLI only when the user ran
//! it. HTTP is a port ([`Post`]): the app passes its own client, tests a
//! fake.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use serde::Deserialize;
use spectra_rt::BoxFuture;

use super::{FlowError, Form, Io, LoginFlow, Method, SignedIn, Step};
use crate::model::Fields;

/// Nextcloud drops a login flow after 20 minutes.
pub const TIMEOUT: Duration = Duration::from_secs(20 * 60);
pub const POLL_EVERY: Duration = Duration::from_secs(3);
/// Polls in [`TIMEOUT`].
pub const POLLS: u64 = TIMEOUT.as_secs() / POLL_EVERY.as_secs();

/// An HTTP answer: its status and body.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    pub body: String,
}

/// POSTs `body` (`application/x-www-form-urlencoded`) to `url`: no
/// credentials, redirects not followed. The error is a kind ("timeout",
/// "connection error"), never the URL or the server's text.
pub type Post =
    Arc<dyn Fn(String, String) -> BoxFuture<'static, Result<Reply, &'static str>> + Send + Sync>;
pub type Sleep = Arc<dyn Fn(Duration) -> BoxFuture<'static, ()> + Send + Sync>;

/// The runtime's sleep.
pub fn rt_sleep() -> Sleep {
    Arc::new(|d| Box::pin(spectra_rt::time::sleep(d)))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum V2Error {
    BadUrl(String),
    /// The server did not start a flow (not a Nextcloud, or too old).
    NoFlow(String),
    /// The flow's poll address is on another server.
    OtherOrigin,
    TimedOut,
}

impl V2Error {
    /// The kind an app words (the sign-in's error).
    pub fn kind(&self) -> &'static str {
        match self {
            Self::BadUrl(_) => "bad_url",
            Self::NoFlow(_) => "no_flow",
            Self::OtherOrigin => "other_origin",
            Self::TimedOut => "timed_out",
        }
    }
}

impl fmt::Display for V2Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadUrl(e) => write!(f, "the url {e}"),
            Self::NoFlow(why) => write!(f, "the server did not start a Nextcloud login ({why})"),
            Self::OtherOrigin => f.write_str("the server named another address to poll; refused"),
            Self::TimedOut => f.write_str("no login within 20 minutes"),
        }
    }
}

impl std::error::Error for V2Error {}

/// The server's base address from what the user typed: no trailing slash,
/// nothing from `/remote.php` or `/index.php` on.
pub fn base_url(url: &str) -> String {
    let mut u = url.trim().trim_end_matches('/').to_string();
    for cut in ["/remote.php", "/index.php"] {
        if let Some(i) = u.find(cut) {
            u.truncate(i);
        }
    }
    u
}

/// https, or plain http to this computer only.
pub fn check_url(url: &str) -> Result<(), String> {
    let Some((scheme, rest)) = url.split_once("://") else {
        return Err("must start with https://".into());
    };
    let host = crate::wire::host(url);
    if host.is_empty() || rest.starts_with(['/', '?', '#']) {
        return Err("has no host".into());
    }
    match scheme {
        "https" => Ok(()),
        "http" if matches!(host.as_str(), "127.0.0.1" | "localhost" | "::1") => Ok(()),
        "http" => Err("must be https:// (plain http only to localhost)".into()),
        _ => Err("must start with https://".into()),
    }
}

/// `scheme://host[:port]` of an address.
pub fn origin(url: &str) -> Option<&str> {
    let (scheme, rest) = url.split_once("://")?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    Some(&url[..scheme.len() + 3 + end])
}

#[derive(Deserialize)]
struct PollAt {
    token: String,
    endpoint: String,
}

#[derive(Deserialize)]
struct Start {
    poll: PollAt,
    login: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Done {
    login_name: String,
    app_password: String,
}

/// A started flow: the page for the browser, where to poll. `Debug` shows
/// only the base (the poll token is a secret).
pub struct Started {
    /// The server's base address (no `/remote.php/dav`).
    pub base: String,
    /// The login page for the browser.
    pub login: String,
    endpoint: String,
    body: String,
}

impl fmt::Debug for Started {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Started({:?})", self.base)
    }
}

/// The user approved: their login name and a new app password.
pub struct Approved {
    pub user: String,
    pub app_password: String,
}

impl fmt::Debug for Approved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Approved({:?}, <hidden>)", self.user)
    }
}

fn form_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Starts a flow at the server `url` names (any address of it).
pub async fn begin(post: &Post, url: &str) -> Result<Started, V2Error> {
    let base = base_url(url);
    check_url(&base).map_err(V2Error::BadUrl)?;
    let r = post(format!("{base}/index.php/login/v2"), String::new())
        .await
        .map_err(|e| V2Error::NoFlow(e.into()))?;
    if r.status != 200 {
        return Err(V2Error::NoFlow(format!("HTTP {}", r.status)));
    }
    let start: Start =
        serde_json::from_str(&r.body).map_err(|_| V2Error::NoFlow("unexpected reply".into()))?;
    if origin(&start.poll.endpoint) != origin(&base) {
        return Err(V2Error::OtherOrigin);
    }
    Ok(Started {
        body: format!("token={}", form_encode(&start.poll.token)),
        endpoint: start.poll.endpoint,
        login: start.login,
        base,
    })
}

/// Asks once; `None` until the user approved (404) or on a hiccup.
pub async fn poll(post: &Post, s: &Started) -> Option<Approved> {
    let r = post(s.endpoint.clone(), s.body.clone()).await.ok()?;
    if r.status != 200 {
        return None;
    }
    let d = serde_json::from_str::<Done>(&r.body).ok()?;
    Some(Approved {
        user: d.login_name,
        app_password: d.app_password,
    })
}

/// Polls until approved, or [`V2Error::TimedOut`] after 20 minutes (a CLI's
/// wait; the app's sign-in also stops on Cancel).
pub async fn wait(post: &Post, sleep: &Sleep, s: &Started) -> Result<Approved, V2Error> {
    for _ in 0..POLLS {
        sleep(POLL_EVERY).await;
        if let Some(done) = poll(post, s).await {
            return Ok(done);
        }
    }
    Err(V2Error::TimedOut)
}

/// What an approved flow brings back to the app: the app password for
/// the keyring, `url` (the base address) and `username`.
pub fn signed_in(base: &str, done: Approved) -> SignedIn {
    let mut fields = Fields::new();
    fields.insert("url".into(), base.into());
    fields.insert("username".into(), done.user.into());
    SignedIn {
        secrets: vec![(None, done.app_password)],
        fields,
        server: Some("Nextcloud".into()),
    }
}

/// The app's sign-in: the form's `url`, the login page as a browser step
/// (the app opens it, because the user pressed Continue), then polls until
/// approved, 20 minutes or Cancel.
pub struct LoginV2 {
    pub post: Post,
    pub sleep: Sleep,
}

impl LoginFlow for LoginV2 {
    fn methods(&self) -> Vec<Method> {
        vec![Method::Device]
    }

    fn run<'a>(&'a self, form: Form, io: &'a mut Io) -> BoxFuture<'a, Result<SignedIn, FlowError>> {
        Box::pin(async move {
            io.show(Step::Checking);
            let url = form.field("url").unwrap_or_default();
            let s = begin(&self.post, url)
                .await
                .map_err(|e| FlowError(e.kind()))?;
            io.show(Step::Browser {
                url: s.login.clone(),
                redirect: None,
                paste: false,
            });
            for _ in 0..POLLS {
                // Cancel (or the app gone) ends it; other answers mean nothing here.
                spectra_rt::select! {
                    r = io.next() => { r?; continue; },
                    () = (self.sleep)(POLL_EVERY) => {},
                }
                if let Some(done) = poll(&self.post, &s).await {
                    return Ok(signed_in(&s.base, done));
                }
            }
            Err(FlowError(V2Error::TimedOut.kind()))
        })
    }
}

#[cfg(test)]
mod tests;
