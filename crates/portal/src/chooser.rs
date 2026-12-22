//! The file chooser (`org.freedesktop.portal.FileChooser`). The answer
//! comes as the Request object's `Response` signal, not as the call's
//! reply: the signal is listened for before the call is made.

use std::collections::HashMap;
use std::fmt;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicU64, Ordering};

use spectra_rt::stream::StreamExt;
use zbus::message::Type as MsgType;
use zbus::{Connection, MatchRule, MessageStream};
use zbus::{OwnedObjectPath, OwnedVariant, Variant};

use crate::{CHOOSER, NAME, PATH, REQUEST, request_path};

/// What to ask for.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Kind {
    /// Files to open, several allowed.
    #[default]
    Open,
    /// One folder.
    Folder,
    /// Where to save, under a suggested file name (empty: none).
    Save { name: String },
}

/// One chooser: what it asks, its title, where it starts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ask {
    pub kind: Kind,
    pub title: String,
    /// The asking window's handle, or empty.
    pub parent: String,
    /// The folder it starts in; empty: the chooser's own choice.
    pub folder: String,
}

/// What the chooser answered.
#[derive(Clone, Debug, PartialEq)]
pub enum Picked {
    /// The picked URIs (`file://…`, percent-encoded; `uri::path` reads one).
    Uris(Vec<String>),
    Cancelled,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// No portal on the bus.
    NoPortal,
    /// A portal without a FileChooser.
    NoChooser,
    Failed(String),
}

impl Error {
    /// No chooser here at all: an app may show its own dialog instead.
    pub fn unavailable(&self) -> bool {
        matches!(self, Error::NoPortal | Error::NoChooser)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NoPortal => f.write_str("no file chooser: xdg-desktop-portal is not running"),
            Error::NoChooser => f.write_str("no file chooser: the portal has no FileChooser"),
            Error::Failed(s) => write!(f, "file chooser: {s}"),
        }
    }
}

impl std::error::Error for Error {}

/// By the D-Bus error's name, whichever zbus error carries it.
fn error(e: zbus::Error) -> Error {
    let s = e.to_string();
    let has = |n: &[&str]| {
        n.iter()
            .any(|n| s.contains(&format!("org.freedesktop.DBus.Error.{n}")))
    };
    if has(&["ServiceUnknown", "NameHasNoOwner"]) {
        Error::NoPortal
    } else if has(&["UnknownMethod", "UnknownInterface", "UnknownObject"]) {
        Error::NoChooser
    } else {
        Error::Failed(s)
    }
}

fn token() -> String {
    static N: AtomicU64 = AtomicU64::new(0);
    format!(
        "spectra_{}_{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    )
}

async fn responses(conn: &Connection, path: &str) -> zbus::Result<MessageStream> {
    let rule = MatchRule::builder()
        .msg_type(MsgType::Signal)
        .interface(REQUEST)
        .member("Response")
        .path(path.to_owned())
        .build()?;
    MessageStream::for_match_rule(rule, conn, NonZeroUsize::new(4)).await
}

/// A path as the portal takes it: bytes ending in a NUL.
fn bytes(path: &str) -> Vec<u8> {
    let mut b = path.as_bytes().to_vec();
    b.push(0);
    b
}

/// The method and its options for `ask`.
fn call(ask: &Ask, token: &str) -> (&'static str, HashMap<&'static str, Variant<'static>>) {
    let mut o: HashMap<&str, Variant> = HashMap::new();
    o.insert("handle_token", Variant::from(token.to_owned()));
    o.insert("modal", Variant::from(true));
    if !ask.folder.is_empty() {
        o.insert("current_folder", Variant::from(bytes(&ask.folder)));
    }
    let method = match &ask.kind {
        Kind::Open => {
            o.insert("multiple", Variant::from(true));
            "OpenFile"
        }
        Kind::Folder => {
            o.insert("directory", Variant::from(true));
            "OpenFile"
        }
        Kind::Save { name } => {
            if !name.is_empty() {
                o.insert("current_name", Variant::from(name.clone()));
            }
            "SaveFile"
        }
    };
    (method, o)
}

/// Shows the chooser on `conn`'s bus and waits until it closes.
pub async fn pick(conn: &Connection, ask: &Ask) -> Result<Picked, Error> {
    let token = token();
    let me = conn
        .unique_name()
        .ok_or_else(|| Error::Failed("no unique name on the bus".into()))?
        .to_string();
    let path = request_path(&me, &token);
    let mut stream = responses(conn, &path).await.map_err(error)?;
    let (method, opts) = call(ask, &token);
    let reply = conn
        .call_method(
            Some(NAME),
            PATH,
            Some(CHOOSER),
            method,
            &(ask.parent.as_str(), ask.title.as_str(), opts),
        )
        .await
        .map_err(error)?;
    let handle: OwnedObjectPath = reply.body().deserialize().map_err(error)?;
    // An old portal ignores the token: its own path, listened for now.
    if handle.as_str() != path {
        stream = responses(conn, handle.as_str()).await.map_err(error)?;
    }
    let m = stream
        .next()
        .await
        .ok_or_else(|| Error::Failed("the portal went away".into()))?
        .map_err(error)?;
    let (code, results): (u32, HashMap<String, OwnedVariant>) =
        m.body().deserialize().map_err(error)?;
    match code {
        0 => Ok(Picked::Uris(
            results
                .get("uris")
                .and_then(|v| v.try_clone().ok())
                .and_then(|v| Vec::<String>::try_from(v).ok())
                .unwrap_or_default(),
        )),
        1 => Ok(Picked::Cancelled),
        _ => Err(Error::Failed("failed".into())),
    }
}

#[cfg(test)]
mod tests;
