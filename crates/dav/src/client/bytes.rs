//! A file's bytes (a contact's photo, an attachment) on the account's own
//! server: a link elsewhere is never followed, so the sign-in and who asks
//! stay with that server.

use super::Dav;
use crate::error::DavError;
use crate::http::{NetError, Request, TOO_LARGE};
use crate::url::resolve;

impl Dav {
    /// GETs `href` (absolute, or relative to `base`) as bytes, at most
    /// `limit` of them. `Redirect` when it, or a redirect, leaves `base`'s
    /// origin (nothing is sent then); `BadReply` when it is larger.
    pub async fn get_bytes(&self, base: &str, href: &str, limit: u64) -> Result<Vec<u8>, DavError> {
        let url = resolve(base, href).ok_or(DavError::Redirect)?;
        let mut req = Request::new("GET", url);
        req.max_bytes = Some(limit);
        match self.send(req).await {
            Ok((_, r)) if r.bytes.len() as u64 <= limit => Ok(r.bytes),
            Ok(_) | Err(DavError::Net(NetError::Network(TOO_LARGE))) => Err(DavError::BadReply),
            Err(e) => Err(e),
        }
    }
}
