//! WebDAV for CalDAV and CardDAV (shell decision 186): the transport
//! (`http`, an injected port with a ureq adapter), the multistatus reader
//! (`xml`), the client (`Dav`: discovery, PROPFIND, REPORT, PUT, DELETE
//! with ETags) and URL and principal helpers (`url`). What a calendar or an
//! address book holds (iCalendar, vCard) stays in the apps. Feature `fake`:
//! a fake DAV server for tests; `login-v2`: the transport as the Nextcloud
//! Login Flow v2's HTTP port.

pub mod client;
pub mod error;
pub mod http;
pub mod service;
pub mod url;
pub mod xml;

#[cfg(any(test, feature = "fake"))]
pub mod fake;
#[cfg(feature = "login-v2")]
pub mod login;

pub use client::{Dav, Delta, Home, Object, Put, writable};
pub use error::DavError;
pub use http::{Auth, NetError, Request, Response, Transport, system_transport};
pub use service::Service;
pub use url::{last_segment, origin, principal_url, resolve, same_principal};
