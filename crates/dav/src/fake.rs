//! A fake DAV server for tests (feature `fake`): canned replies by method
//! and path, and objects that PUT, DELETE, GET and REPORT work on with ETag
//! preconditions, as a real server does. Every request is logged.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use crate::http::{NetError, Request, Response, TOO_LARGE, Transport};
use crate::service::Service;
use crate::xml;

/// The fake's origin; requests elsewhere get 404.
pub const BASE: &str = "https://dav.example.invalid";
/// The only password the fake accepts.
pub const PASSWORD: &str = "fake-pw";

#[derive(Default)]
pub struct Server {
    pub routes: Mutex<BTreeMap<(String, String), Response>>,
    pub log: Mutex<Vec<Request>>,
    pub offline: Mutex<bool>,
    /// Calendar objects by path: (etag, ics). PUT, DELETE and GET work
    /// on them with ETag preconditions; a REPORT without a route lists
    /// those under its path.
    pub objects: Mutex<BTreeMap<String, (String, String)>>,
    /// Path prefixes where writes get 403.
    pub read_only: Mutex<Vec<String>>,
    pub etags: Mutex<u64>,
    /// Every write in order (path, deleted): the sync-collection log.
    pub changes: Mutex<Vec<(String, bool)>>,
}

impl Server {
    pub fn put_object(&self, path: &str, etag: &str, ics: &str) {
        self.objects
            .lock()
            .unwrap()
            .insert(path.into(), (etag.into(), ics.into()));
        self.logged(path, false);
    }

    pub fn object(&self, path: &str) -> Option<(String, String)> {
        self.objects.lock().unwrap().get(path).cloned()
    }

    /// What a real server does with writes and reports on objects.
    fn store(&self, req: &Request, path: &str) -> Option<Response> {
        let status = |status: u16| {
            Some(Response {
                status,
                ..Default::default()
            })
        };
        let mut objects = self.objects.lock().unwrap();
        let have = objects.get(path).cloned();
        let ro = self
            .read_only
            .lock()
            .unwrap()
            .iter()
            .any(|p| path.starts_with(p.as_str()));
        let precondition = || match (&req.if_match, req.if_none_match, &have) {
            (Some(_), _, None) => false,
            (Some(m), _, Some((e, _))) => m == e,
            (None, true, Some(_)) => false,
            _ => true,
        };
        match req.method {
            "PUT" => {
                if ro {
                    return status(403);
                }
                if !precondition() {
                    return status(412);
                }
                let mut n = self.etags.lock().unwrap();
                *n += 1;
                let etag = format!("\"w{n}\"");
                objects.insert(
                    path.into(),
                    (etag.clone(), req.body.clone().unwrap_or_default()),
                );
                self.logged(path, false);
                Some(Response {
                    status: if have.is_some() { 204 } else { 201 },
                    etag: Some(etag),
                    ..Default::default()
                })
            }
            "DELETE" => {
                if ro {
                    return status(403);
                }
                if have.is_none() {
                    return status(404);
                }
                if !precondition() {
                    return status(412);
                }
                objects.remove(path);
                self.logged(path, true);
                status(204)
            }
            "GET" => have.map(|(e, ics)| Response {
                status: 200,
                etag: Some(e),
                body: ics,
                ..Default::default()
            }),
            "PROPFIND" => Self::etag_list(path, &objects),
            "REPORT" => {
                // The data property the query asks for decides the service.
                let carddav = req
                    .body
                    .as_deref()
                    .is_some_and(|b| b.contains("address-data"));
                let service = if carddav {
                    Service::CardDav
                } else {
                    Service::CalDav
                };
                let b = req.body.as_deref().unwrap_or("");
                if b.contains("sync-collection") {
                    return Some(self.sync_report(req, path, &objects));
                }
                if b.contains("multiget") {
                    return Some(Self::multiget_report(service, b, path, &objects));
                }
                let items: Vec<(String, String, String)> = objects
                    .iter()
                    .filter(|(p, _)| p.starts_with(path))
                    .map(|(p, (e, i))| (p.clone(), e.clone(), i.clone()))
                    .collect();
                let refs: Vec<(&str, &str, &str)> = items
                    .iter()
                    .map(|(a, b, c)| (a.as_str(), b.as_str(), c.as_str()))
                    .collect();
                Some(Response {
                    status: 207,
                    body: report(service, &refs),
                    ..Default::default()
                })
            }
            _ => None,
        }
    }

    pub fn route(&self, method: &str, path: &str, status: u16, body: &str) {
        self.routes.lock().unwrap().insert(
            (method.into(), path.into()),
            Response {
                status,
                body: body.into(),
                ..Default::default()
            },
        );
    }

    /// A canned reply with a binary body (an image).
    pub fn route_bytes(&self, method: &str, path: &str, status: u16, bytes: &[u8]) {
        self.routes.lock().unwrap().insert(
            (method.into(), path.into()),
            Response {
                status,
                bytes: bytes.to_vec(),
                ..Default::default()
            },
        );
    }

    pub fn redirect(&self, method: &str, path: &str, to: &str) {
        self.routes.lock().unwrap().insert(
            (method.into(), path.into()),
            Response {
                status: 301,
                location: Some(to.into()),
                ..Default::default()
            },
        );
    }

    pub fn requests(&self) -> Vec<(String, String)> {
        self.log
            .lock()
            .unwrap()
            .iter()
            .map(|r| (r.method.to_string(), r.url.clone()))
            .collect()
    }

    pub fn count(&self, method: &str) -> usize {
        self.log
            .lock()
            .unwrap()
            .iter()
            .filter(|r| r.method == method)
            .count()
    }

    pub fn transport(self: &Arc<Self>) -> Transport {
        let s = self.clone();
        Arc::new(move |req: Request| {
            let s = s.clone();
            Box::pin(async move {
                s.log.lock().unwrap().push(req.clone());
                if *s.offline.lock().unwrap() {
                    return Err(NetError::Network("connection error"));
                }
                if req.auth.as_ref().map(|a| a.password.as_str()) != Some(PASSWORD) {
                    return Ok(Response {
                        status: 401,
                        ..Default::default()
                    });
                }
                let path = req.url.strip_prefix(BASE).unwrap_or(&req.url).to_string();
                let r = s
                    .routes
                    .lock()
                    .unwrap()
                    .get(&(req.method.into(), path.clone()))
                    .cloned()
                    .or_else(|| s.store(&req, &path));
                let r = r.unwrap_or(Response {
                    status: 404,
                    ..Default::default()
                });
                Ok(match req.max_bytes {
                    Some(n) => as_bytes(r, n)?,
                    None => r,
                })
            })
        })
    }
}

pub fn principal(href: &str, principal: &str) -> String {
    format!(
        r#"<d:multistatus xmlns:d="DAV:"><d:response><d:href>{href}</d:href><d:propstat><d:prop><d:current-user-principal><d:href>{principal}</d:href></d:current-user-principal></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"#
    )
}

/// A principal's home set for `service`.
pub fn home_set(service: Service, href: &str, home: &str) -> String {
    format!(
        r#"<d:multistatus xmlns:d="DAV:" xmlns:s="{}"><d:response><d:href>{href}</d:href><d:propstat><d:prop><s:{}><d:href>{home}</d:href></s:{}></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"#,
        service.ns(),
        service.home_set(),
        service.home_set()
    )
}

/// A REPORT reply: `(href, etag, data)`, the data in `service`'s property.
pub fn report(service: Service, items: &[(&str, &str, &str)]) -> String {
    let data = service.data();
    let mut s = format!(
        r#"<d:multistatus xmlns:d="DAV:" xmlns:s="{}">"#,
        service.ns()
    );
    for (href, etag, body) in items {
        s.push_str(&format!(
            r#"<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:getetag>{etag}</d:getetag><s:{data}>{}</s:{data}></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>"#,
            xml::escape(body)
        ));
    }
    s.push_str("</d:multistatus>");
    s
}
mod sync;

/// What a transport asked for bytes reads: the body as bytes, at most `max`.
fn as_bytes(mut r: Response, max: u64) -> Result<Response, NetError> {
    if r.bytes.is_empty() {
        r.bytes = std::mem::take(&mut r.body).into_bytes();
    }
    if r.bytes.len() as u64 > max {
        return Err(NetError::Network(TOO_LARGE));
    }
    Ok(r)
}
