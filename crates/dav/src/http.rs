//! Injected HTTP: tests pass a fake, the app passes `system_transport(..)`.
//! WebDAV needs PROPFIND and REPORT, so ureq runs with non-standard methods
//! allowed. Redirects are not followed here; the DAV client follows
//! same-origin ones itself (the password must not go to another host).

use std::fmt;
use std::io::ErrorKind;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use spectra_rt::BoxFuture;

/// User name and app password; `Debug` never shows the password.
#[derive(Clone, PartialEq, Eq)]
pub struct Auth {
    pub user: String,
    pub password: String,
}

impl fmt::Debug for Auth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Auth({:?}, <hidden>)", self.user)
    }
}

impl Auth {
    pub fn header(&self) -> String {
        let raw = format!("{}:{}", self.user, self.password);
        format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD.encode(raw)
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub method: &'static str,
    pub url: String,
    /// WebDAV `Depth`.
    pub depth: Option<&'static str>,
    pub content_type: Option<&'static str>,
    pub body: Option<String>,
    pub auth: Option<Auth>,
    /// `If-Match`: write only over this version.
    pub if_match: Option<String>,
    /// `If-None-Match: *`: create only.
    pub if_none_match: bool,
    /// Read the reply as bytes into `Response::bytes`, at most this many
    /// (more: `NetError::Network(TOO_LARGE)`).
    pub max_bytes: Option<u64>,
}

impl Request {
    pub fn new(method: &'static str, url: impl Into<String>) -> Self {
        Self {
            method,
            url: url.into(),
            depth: None,
            content_type: None,
            body: None,
            auth: None,
            if_match: None,
            if_none_match: false,
            max_bytes: None,
        }
    }

    pub fn xml(mut self, depth: &'static str, body: impl Into<String>) -> Self {
        self.depth = Some(depth);
        self.content_type = Some("application/xml; charset=utf-8");
        self.body = Some(body.into());
        self
    }

    pub fn auth(mut self, auth: Option<&Auth>) -> Self {
        self.auth = auth.cloned();
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Response {
    pub status: u16,
    pub location: Option<String>,
    pub etag: Option<String>,
    pub body: String,
    /// The body when the request asked for bytes (`body` is empty then).
    pub bytes: Vec<u8>,
}

/// Why no answer came. Never contains the URL or anything from the server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NetError {
    Timeout,
    /// Our own words for the kind: "connection error", "DNS error", ...
    Network(&'static str),
}

impl fmt::Display for NetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Timeout => f.write_str("timeout"),
            Self::Network(k) => f.write_str(k),
        }
    }
}

pub type Transport =
    Arc<dyn Fn(Request) -> BoxFuture<'static, Result<Response, NetError>> + Send + Sync>;

const BODY_LIMIT: u64 = 64 * 1024 * 1024;

/// The kind when a reply is larger than its limit.
pub const TOO_LARGE: &str = "reply too large";

/// Blocking ureq on the blocking pool, 30 s per request; any status is a
/// response (the caller decides), redirects are returned, not followed.
/// `user_agent` names the app ("Spectra calendar").
pub fn system_transport(user_agent: &'static str) -> Transport {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .max_redirects(0)
        .http_status_as_error(false)
        .allow_non_standard_methods(true)
        .user_agent(user_agent)
        .build();
    let agent = ureq::Agent::from(config);
    Arc::new(move |req: Request| {
        let agent = agent.clone();
        Box::pin(async move {
            spectra_rt::spawn_blocking(move || send(&agent, req))
                .await
                .map_err(|_| NetError::Network("request task failed"))?
        })
    })
}

fn send(agent: &ureq::Agent, req: Request) -> Result<Response, NetError> {
    let method =
        http::Method::from_bytes(req.method.as_bytes()).map_err(|_| NetError::Network("error"))?;
    let mut b = http::Request::builder().method(method).uri(&req.url);
    if let Some(d) = req.depth {
        b = b.header("Depth", d);
    }
    if let Some(c) = req.content_type {
        b = b.header("Content-Type", c);
    }
    if let Some(a) = &req.auth {
        b = b.header("Authorization", a.header());
    }
    if let Some(e) = &req.if_match {
        b = b.header("If-Match", e.as_str());
    }
    if req.if_none_match {
        b = b.header("If-None-Match", "*");
    }
    let max_bytes = req.max_bytes;
    let body = req.body.unwrap_or_default();
    let request = b.body(body).map_err(|_| NetError::Network("error"))?;
    let mut resp = agent.run(request).map_err(|e| error_kind(&e))?;
    let header = |name: &str| {
        resp.headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string)
    };
    let location = header("location");
    let etag = header("etag");
    let status = resp.status().as_u16();
    let reader = resp.body_mut().with_config();
    let (body, bytes) = match max_bytes {
        Some(n) => (Ok(String::new()), reader.limit(n).read_to_vec()),
        None => (reader.limit(BODY_LIMIT).read_to_string(), Ok(Vec::new())),
    };
    Ok(Response {
        status,
        location,
        etag,
        body: body.map_err(|e| error_kind(&e))?,
        bytes: bytes.map_err(|e| error_kind(&e))?,
    })
}

/// Our own words only, never the text of `e` (ureq errors can embed the URL).
fn error_kind(e: &ureq::Error) -> NetError {
    NetError::Network(match e {
        ureq::Error::Timeout(_) => return NetError::Timeout,
        ureq::Error::HostNotFound => "DNS error",
        ureq::Error::ConnectionFailed => "connection error",
        ureq::Error::Tls(_)
        | ureq::Error::Rustls(_)
        | ureq::Error::Pem(_)
        | ureq::Error::TlsRequired => "TLS error",
        ureq::Error::Protocol(_) => "protocol error",
        ureq::Error::BodyExceedsLimit(_) => TOO_LARGE,
        ureq::Error::Io(io) => io_kind(io),
        _ => "error",
    })
}

fn io_kind(e: &std::io::Error) -> &'static str {
    match e.kind() {
        ErrorKind::TimedOut => "timeout",
        ErrorKind::ConnectionRefused
        | ErrorKind::ConnectionReset
        | ErrorKind::ConnectionAborted
        | ErrorKind::NotConnected
        | ErrorKind::BrokenPipe
        | ErrorKind::UnexpectedEof
        | ErrorKind::AddrNotAvailable
        | ErrorKind::HostUnreachable
        | ErrorKind::NetworkUnreachable
        | ErrorKind::NetworkDown => "connection error",
        ErrorKind::InvalidData => "TLS or invalid data",
        _ if e.to_string().contains("failed to lookup address") => "DNS error",
        _ => "network error",
    }
}

#[cfg(test)]
mod tests;
