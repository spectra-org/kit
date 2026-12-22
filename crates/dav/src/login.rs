//! The DAV transport as the Nextcloud Login Flow v2's HTTP port
//! (`spectra_accounts::flow::login_v2::Post`), for apps that sign in to a
//! Nextcloud they then reach over DAV.

use std::sync::Arc;

use spectra_accounts::flow::login_v2::{Post, Reply};

use crate::http::{NetError, Request, Transport};

/// A form POST, no credentials, redirects not followed (the transport never
/// follows them).
pub fn post(t: Transport) -> Post {
    Arc::new(move |url: String, body: String| {
        let t = t.clone();
        Box::pin(async move {
            let mut r = Request::new("POST", url);
            r.content_type = Some("application/x-www-form-urlencoded");
            r.body = Some(body);
            let resp = t(r).await.map_err(|e| match e {
                NetError::Timeout => "timeout",
                NetError::Network(k) => k,
            })?;
            Ok(Reply {
                status: resp.status,
                body: resp.body,
            })
        })
    })
}
