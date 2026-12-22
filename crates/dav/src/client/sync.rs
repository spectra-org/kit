//! Keeping a collection in step: `sync-collection` (RFC 6578) when the
//! server gives a sync token, else the ETags of every member (PROPFIND
//! depth 1); then the changed objects' data by multiget.

use super::Dav;
use crate::error::DavError;
use crate::service::Service;
use crate::url::{origin, resolve};
use crate::xml::{self, DAV};

/// What changed since a sync token.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Delta {
    /// The token to ask with next time.
    pub token: String,
    /// Changed or new members: absolute URL and ETag.
    pub changed: Vec<(String, Option<String>)>,
    /// Members gone: absolute URLs.
    pub removed: Vec<String>,
}

/// One object with its data (a vCard, an iCalendar).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Object {
    pub url: String,
    pub etag: Option<String>,
    pub data: String,
}

fn sync_body(token: Option<&str>) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<d:sync-collection xmlns:d="DAV:"><d:sync-token>{}</d:sync-token><d:sync-level>1</d:sync-level><d:prop><d:getetag/></d:prop></d:sync-collection>"#,
        xml::escape(token.unwrap_or(""))
    )
}

const PROPFIND_ETAGS: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:"><d:prop><d:getetag/><d:resourcetype/></d:prop></d:propfind>"#;

/// `url`'s path (what a multiget names).
fn path_of(url: &str) -> String {
    origin(url).map_or(url, |o| &url[o.len()..]).to_string()
}

fn same(a: &str, b: &str) -> bool {
    a.trim_end_matches('/') == b.trim_end_matches('/')
}

impl Dav {
    /// The changes in `url` since `token` (`None`: everything, the first
    /// time). `Ok(None)`: the server no longer knows the token (RFC 6578
    /// 3.2: 403 or 409); ask again without one.
    pub async fn sync_collection(
        &self,
        url: &str,
        token: Option<&str>,
    ) -> Result<Option<Delta>, DavError> {
        let (at, resp) = match self
            .send(crate::http::Request::new("REPORT", url).xml("1", sync_body(token)))
            .await
        {
            Ok(r) => r,
            Err(DavError::Forbidden | DavError::Status(409)) if token.is_some() => {
                return Ok(None);
            }
            Err(e) => return Err(e),
        };
        let r = xml::multistatus(&resp.body).map_err(|_| DavError::BadReply)?;
        let mut d = Delta {
            token: xml::sync_token(&resp.body).ok_or(DavError::BadReply)?,
            ..Default::default()
        };
        for x in r {
            let Some(u) = resolve(&at, &x.href) else {
                continue;
            };
            if same(&u, &at) {
                continue;
            }
            if x.status == Some(404) {
                d.removed.push(u);
            } else {
                d.changed.push((u, x.text(DAV, "getetag")));
            }
        }
        Ok(Some(d))
    }

    /// Every member of `url` (not sub-collections) with its ETag.
    pub async fn etags(&self, url: &str) -> Result<Vec<(String, Option<String>)>, DavError> {
        let (at, r) = self.propfind(url, "1", PROPFIND_ETAGS).await?;
        let coll = xml::key(DAV, "collection");
        Ok(r.into_iter()
            .filter(|x| {
                !x.prop(DAV, "resourcetype")
                    .is_some_and(|p| p.children.contains(&coll))
            })
            .filter_map(|x| {
                let u = resolve(&at, &x.href)?;
                (!same(&u, &at)).then(|| (u, x.text(DAV, "getetag")))
            })
            .collect())
    }

    /// The data of `urls` in collection `url`, by multiget; a member that
    /// is gone meanwhile is left out.
    pub async fn multiget(
        &self,
        service: Service,
        url: &str,
        urls: &[String],
    ) -> Result<Vec<Object>, DavError> {
        if urls.is_empty() {
            return Ok(Vec::new());
        }
        let paths: Vec<String> = urls.iter().map(|u| path_of(u)).collect();
        let (at, r) = self.report(url, "1", &service.multiget(&paths)).await?;
        Ok(r.into_iter()
            .filter_map(|x| {
                let data = x.prop(service.ns(), service.data())?.text.clone();
                Some(Object {
                    url: resolve(&at, &x.href)?,
                    etag: x.text(DAV, "getetag"),
                    data,
                })
            })
            .collect())
    }
}
