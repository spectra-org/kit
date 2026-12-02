//! Test connection, as a port: the wizard's server step and an account's
//! detail ask a kind's
//! [`ConnectionTest`] whether the server answers as that kind and takes the
//! credentials given. Nothing is saved by it. The answer's problem is one
//! of the shared [`Problem`] kinds, which the QML kit words.

use spectra_rt::BoxFuture;

use crate::flow::Form;
use crate::model::Fields;
use crate::wire::CheckView;

/// Why a test failed, in kinds every app shares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The certificate was not accepted.
    Tls,
    /// The name was not found.
    Dns,
    /// Nothing answered at that address.
    Connection,
    Timeout,
    Network,
    /// 404: the wrong address on the right server.
    NotFound,
    /// A login page (a proxy like Authelia) answered instead.
    LoginPage,
    /// The proxy in front refused its user or password.
    ProxyAuth,
    /// Wrong user, password or token.
    Auth,
    /// Something answered, but not this kind of server.
    WrongKind,
    /// The server answered with an error.
    Server,
    /// Not https (http only to localhost, a private address, .local).
    BadUrl,
}

impl Problem {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tls => "tls",
            Self::Dns => "dns",
            Self::Connection => "connection",
            Self::Timeout => "timeout",
            Self::Network => "network",
            Self::NotFound => "not_found",
            Self::LoginPage => "login_page",
            Self::ProxyAuth => "proxy_auth",
            Self::Auth => "auth",
            Self::WrongKind => "wrong_kind",
            Self::Server => "server",
            Self::BadUrl => "bad_url",
        }
    }
}

/// What a test found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub ok: bool,
    /// With `ok`: `unchecked` (only the server was checked) or a kind's.
    pub warn: Option<String>,
    pub server: Option<String>,
    pub latency_ms: Option<u64>,
    pub problem: Option<Problem>,
    pub details: Fields,
}

impl Outcome {
    pub fn failed(p: Problem) -> Self {
        Self {
            problem: Some(p),
            ..Default::default()
        }
    }

    /// The view for `state.<app>.check`.
    pub fn view(&self, account: &str) -> CheckView {
        CheckView {
            account: account.into(),
            step: "done".into(),
            ok: self.ok,
            warn: self.warn.clone(),
            server: self.server.clone(),
            latency_ms: self.latency_ms,
            problem: self.problem.map(|p| p.as_str().into()),
            details: self.details.clone(),
        }
    }
}

/// A kind's server check. `form` holds the address and whatever
/// credentials were typed (none: only the server is checked, `unchecked`).
pub trait ConnectionTest: Send + Sync {
    fn test<'a>(&'a self, form: &'a Form) -> BoxFuture<'a, Outcome>;
}

/// https, or http only to localhost, a private IPv4 address or `.local`
/// (the apps' rule).
pub fn url_allowed(url: &str) -> bool {
    if url.starts_with("https://") {
        return url.len() > "https://".len();
    }
    let Some(rest) = url.strip_prefix("http://") else {
        return false;
    };
    let h = crate::wire::host(rest);
    if h == "localhost" || h == "::1" || h.ends_with(".local") {
        return true;
    }
    match h.parse::<std::net::Ipv4Addr>() {
        Ok(ip) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        assert!(url_allowed("https://x.example.net"));
        assert!(!url_allowed("https://"));
        assert!(url_allowed("http://127.0.0.1:5232/"));
        assert!(url_allowed("http://localhost:4533"));
        assert!(url_allowed("http://192.168.1.4:8123"));
        assert!(url_allowed("http://ha.local:8123"));
        assert!(!url_allowed("http://example.net"));
        assert!(!url_allowed("ftp://x"));
    }

    #[test]
    fn the_view() {
        let v = Outcome::failed(Problem::LoginPage).view("work");
        assert_eq!(v.problem.as_deref(), Some("login_page"));
        assert!(!v.ok);
        assert_eq!(v.step, "done");
    }
}
