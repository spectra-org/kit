//! The fake's sync-collection and multiget: every write is logged, a sync
//! token is the log's length (`fake-sync-<n>`).

use super::{Server, report};
use crate::http::{Request, Response};
use crate::service::Service;

pub const TOKEN: &str = "fake-sync-";

impl Server {
    /// Logs a write (deleted or not) for sync-collection.
    pub(super) fn logged(&self, path: &str, deleted: bool) {
        self.changes.lock().unwrap().push((path.into(), deleted));
    }

    /// A sync-collection REPORT on `path`.
    pub(super) fn sync_report(
        &self,
        req: &Request,
        path: &str,
        objects: &std::collections::BTreeMap<String, (String, String)>,
    ) -> Response {
        let body = req.body.as_deref().unwrap_or("");
        let given = body
            .split("<d:sync-token>")
            .nth(1)
            .and_then(|r| r.split('<').next())
            .unwrap_or("");
        let changes = self.changes.lock().unwrap();
        let since = if given.is_empty() {
            Some(0)
        } else {
            given
                .strip_prefix(TOKEN)
                .and_then(|n| n.parse::<usize>().ok())
                .filter(|n| *n <= changes.len())
        };
        let Some(since) = since else {
            return Response {
                status: 403,
                ..Default::default()
            };
        };
        let mut seen = std::collections::BTreeSet::new();
        let mut s = String::from(r#"<d:multistatus xmlns:d="DAV:">"#);
        for (p, _) in changes[since..].iter().rev() {
            if !p.starts_with(path) || !seen.insert(p.clone()) {
                continue;
            }
            match objects.get(p) {
                Some((etag, _)) => s.push_str(&format!(
                    r#"<d:response><d:href>{p}</d:href><d:propstat><d:prop><d:getetag>{etag}</d:getetag></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>"#
                )),
                None if since > 0 => s.push_str(&format!(
                    r#"<d:response><d:href>{p}</d:href><d:status>HTTP/1.1 404 Not Found</d:status></d:response>"#
                )),
                None => {}
            }
        }
        s.push_str(&format!(
            "<d:sync-token>{TOKEN}{}</d:sync-token></d:multistatus>",
            changes.len()
        ));
        Response {
            status: 207,
            body: s,
            ..Default::default()
        }
    }

    /// A multiget: only the named members.
    pub(super) fn multiget_report(
        service: Service,
        body: &str,
        path: &str,
        objects: &std::collections::BTreeMap<String, (String, String)>,
    ) -> Response {
        let named: Vec<&str> = body
            .split("<d:href>")
            .skip(1)
            .filter_map(|r| r.split('<').next())
            .collect();
        let items: Vec<(&str, &str, &str)> = objects
            .iter()
            .filter(|(p, _)| p.starts_with(path) && named.contains(&p.as_str()))
            .map(|(p, (e, d))| (p.as_str(), e.as_str(), d.as_str()))
            .collect();
        Response {
            status: 207,
            body: report(service, &items),
            ..Default::default()
        }
    }

    /// A PROPFIND on a collection holding objects: their ETags.
    pub(super) fn etag_list(
        path: &str,
        objects: &std::collections::BTreeMap<String, (String, String)>,
    ) -> Option<Response> {
        let mine: Vec<_> = objects
            .iter()
            .filter(|(p, _)| p.starts_with(path))
            .collect();
        if mine.is_empty() || !path.ends_with('/') {
            return None;
        }
        let mut s = format!(
            r#"<d:multistatus xmlns:d="DAV:"><d:response><d:href>{path}</d:href><d:propstat><d:prop><d:resourcetype><d:collection/></d:resourcetype></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>"#
        );
        for (p, (e, _)) in mine {
            s.push_str(&format!(
                r#"<d:response><d:href>{p}</d:href><d:propstat><d:prop><d:getetag>{e}</d:getetag><d:resourcetype/></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>"#
            ));
        }
        s.push_str("</d:multistatus>");
        Some(Response {
            status: 207,
            body: s,
            ..Default::default()
        })
    }
}
