//! The WebDAV client: discovery (current-user-principal, the service's home
//! set, its `.well-known` path), PROPFIND, REPORT, PUT and DELETE with ETag
//! preconditions. Every request carries basic auth; redirects are followed
//! only within the same origin, so the password never leaves it.

use crate::error::DavError;
use crate::http::{Auth, Request, Response, Transport};
use crate::service::Service;
use crate::url::{origin, resolve};
use crate::xml::{self, DAV, DavResponse};

/// Where discovery led: the user's principal and the service's home.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home {
    pub principal: String,
    pub home: String,
}

/// The precondition of a PUT.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Put {
    /// `If-None-Match: *`: only if nothing is there.
    Create,
    /// `If-Match`: only over this version.
    Over(String),
    /// Unconditional (overwrite).
    Force,
}

/// Whether a collection's `current-user-privilege-set` allows writing;
/// no such property: assume yes (the server says no at the write).
pub fn writable(x: &DavResponse) -> bool {
    let Some(p) = x.prop(DAV, "current-user-privilege-set") else {
        return true;
    };
    ["write", "write-content", "all"]
        .iter()
        .any(|w| p.children.contains(&xml::key(DAV, w)))
}

pub struct Dav {
    transport: Transport,
    auth: Option<Auth>,
}

const MAX_REDIRECTS: usize = 3;

impl Dav {
    pub fn new(transport: Transport, auth: Option<Auth>) -> Self {
        Self { transport, auth }
    }

    /// Sends `req`, following same-origin redirects; 2xx (and 207) is Ok,
    /// with the URL that answered.
    pub async fn send(&self, mut req: Request) -> Result<(String, Response), DavError> {
        req.auth = self.auth.clone();
        for _ in 0..=MAX_REDIRECTS {
            let url = req.url.clone();
            let resp = (self.transport)(req.clone()).await.map_err(DavError::Net)?;
            match resp.status {
                200..=299 => return Ok((url, resp)),
                301 | 302 | 303 | 307 | 308 => {
                    let to = resp.location.as_deref().ok_or(DavError::Redirect)?;
                    req.url = resolve(&url, to).ok_or(DavError::Redirect)?;
                }
                401 => return Err(DavError::Auth),
                403 => return Err(DavError::Forbidden),
                404 => return Err(DavError::NotFound),
                412 => return Err(DavError::Conflict),
                s => return Err(DavError::Status(s)),
            }
        }
        Err(DavError::Redirect)
    }

    /// A PROPFIND or REPORT with an XML body; the URL that answered and
    /// the multistatus.
    pub async fn multistatus(
        &self,
        method: &'static str,
        url: &str,
        depth: &'static str,
        body: &str,
    ) -> Result<(String, Vec<DavResponse>), DavError> {
        let (at, resp) = self
            .send(Request::new(method, url).xml(depth, body))
            .await?;
        let r = xml::multistatus(&resp.body).map_err(|_| DavError::BadReply)?;
        Ok((at, r))
    }

    pub async fn propfind(
        &self,
        url: &str,
        depth: &'static str,
        body: &str,
    ) -> Result<(String, Vec<DavResponse>), DavError> {
        self.multistatus("PROPFIND", url, depth, body).await
    }

    pub async fn report(
        &self,
        url: &str,
        depth: &'static str,
        body: &str,
    ) -> Result<(String, Vec<DavResponse>), DavError> {
        self.multistatus("REPORT", url, depth, body).await
    }

    /// The principal URL from `url`, if it names one.
    async fn principal_at(&self, url: &str) -> Result<Option<String>, DavError> {
        let (at, r) = self.propfind(url, "0", xml::PROPFIND_PRINCIPAL).await?;
        Ok(r.iter()
            .find_map(|x| x.href_in(DAV, "current-user-principal"))
            .and_then(|h| resolve(&at, &h)))
    }

    /// The principal and the service's home from the account's address.
    pub async fn discover(&self, url: &str, service: Service) -> Result<Home, DavError> {
        let none = DavError::NoHome(service);
        let principal = match self.principal_at(url).await {
            Ok(Some(p)) => p,
            Ok(None) | Err(DavError::NotFound) | Err(DavError::Status(_)) => {
                let o = origin(url).ok_or(none.clone())?;
                let wk = format!("{o}{}", service.well_known());
                match self.principal_at(&wk).await {
                    Ok(Some(p)) => p,
                    Ok(None) | Err(DavError::NotFound) => return Err(none),
                    Err(e) => return Err(e),
                }
            }
            Err(e) => return Err(e),
        };
        let body = service.propfind_home();
        let (at, r) = self.propfind(&principal, "0", &body).await?;
        let home = r
            .iter()
            .find_map(|x| x.href_in(service.ns(), service.home_set()))
            .and_then(|h| resolve(&at, &h))
            .ok_or(none)?;
        Ok(Home { principal, home })
    }

    /// A principal's `displayname`; `None` when it has none.
    pub async fn display_name(&self, url: &str) -> Result<Option<String>, DavError> {
        let (_, r) = self.propfind(url, "0", xml::PROPFIND_DISPLAYNAME).await?;
        Ok(r.iter().find_map(|x| x.text(DAV, "displayname")))
    }

    /// Writes one object (`content_type`: `text/calendar; charset=utf-8`,
    /// `text/vcard; charset=utf-8`); the new ETag when the server gives one
    /// (it may not, if it changed the data).
    pub async fn put(
        &self,
        url: &str,
        content_type: &'static str,
        body: &str,
        cond: Put,
    ) -> Result<Option<String>, DavError> {
        let mut req = Request::new("PUT", url);
        req.content_type = Some(content_type);
        req.body = Some(body.to_string());
        match cond {
            Put::Create => req.if_none_match = true,
            Put::Over(e) => req.if_match = Some(e),
            Put::Force => {}
        }
        let (_, resp) = self.send(req).await?;
        Ok(resp.etag)
    }

    /// Deletes one object, only if it is still `etag` when given. Already
    /// gone counts as done.
    pub async fn delete(&self, url: &str, etag: Option<&str>) -> Result<(), DavError> {
        let mut req = Request::new("DELETE", url);
        req.if_match = etag.map(str::to_string);
        match self.send(req).await {
            Ok(_) | Err(DavError::NotFound) => Ok(()),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests;

mod bytes;
#[cfg(test)]
mod bytes_tests;
mod sync;
#[cfg(test)]
mod sync_tests;
pub use sync::{Delta, Object};
