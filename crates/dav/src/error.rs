//! Why a DAV request failed. Kinds only: no URL, server text or secret.

use std::fmt;

use crate::http::NetError;
use crate::service::Service;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DavError {
    /// 401: wrong user or app password (revoked?).
    Auth,
    /// 403.
    Forbidden,
    /// 404 where the account's address should be.
    NotFound,
    /// Another status.
    Status(u16),
    /// The server's reply could not be read.
    BadReply,
    /// No calendar or address book home found from the account's address.
    NoHome(Service),
    /// 412 on a write: the resource changed on the server, or (create)
    /// one exists already.
    Conflict,
    /// Another origin (a redirect or a link to fetch) or too many redirects.
    Redirect,
    /// No answer: offline, DNS, refused, TLS, timeout.
    Net(NetError),
}

impl DavError {
    /// The kind for an app's state and protocol.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Auth => "auth",
            Self::Forbidden => "forbidden",
            Self::NotFound => "not_found",
            Self::Status(_) => "server",
            Self::BadReply => "bad_reply",
            Self::NoHome(Service::CalDav) => "no_calendars",
            Self::NoHome(Service::CardDav) => "no_address_books",
            Self::Redirect => "redirect",
            Self::Conflict => "conflict",
            Self::Net(NetError::Timeout) => "timeout",
            Self::Net(_) => "network",
        }
    }

    /// The server could not be reached (as opposed to it saying no).
    pub fn offline(&self) -> bool {
        matches!(self, Self::Net(_))
    }
}

impl fmt::Display for DavError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Auth => f.write_str("login refused (401): wrong user or app password"),
            Self::Forbidden => f.write_str("access refused (403)"),
            Self::NotFound => f.write_str("not found (404): check the account url"),
            Self::Status(s) => write!(f, "server answered HTTP {s}"),
            Self::BadReply => f.write_str("the server's reply could not be read"),
            Self::NoHome(s) => write!(f, "no {} found at the account url", s.collections()),
            Self::Redirect => f.write_str("redirected to another server; refused"),
            Self::Conflict => f.write_str("changed on the server (412)"),
            Self::Net(e) => write!(f, "unreachable ({e})"),
        }
    }
}
