//! The two DAV services: what discovery asks for and what a REPORT's data
//! property is called. Everything else in the client is plain WebDAV.

use crate::xml::{CALDAV, CARDDAV};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    /// RFC 4791: calendars.
    CalDav,
    /// RFC 6352: address books.
    CardDav,
}

impl Service {
    /// The well-known path (RFC 6764) tried when the account's address
    /// names no principal.
    pub fn well_known(self) -> &'static str {
        match self {
            Self::CalDav => "/.well-known/caldav",
            Self::CardDav => "/.well-known/carddav",
        }
    }

    /// The service's namespace.
    pub fn ns(self) -> &'static str {
        match self {
            Self::CalDav => CALDAV,
            Self::CardDav => CARDDAV,
        }
    }

    /// The principal property naming the collections' home.
    pub fn home_set(self) -> &'static str {
        match self {
            Self::CalDav => "calendar-home-set",
            Self::CardDav => "addressbook-home-set",
        }
    }

    /// The property carrying an object's data in a REPORT.
    pub fn data(self) -> &'static str {
        match self {
            Self::CalDav => "calendar-data",
            Self::CardDav => "address-data",
        }
    }

    /// The PROPFIND body asking a principal for its home set.
    pub fn propfind_home(self) -> String {
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<d:propfind xmlns:d="DAV:" xmlns:s="{}"><d:prop><s:{}/></d:prop></d:propfind>"#,
            self.ns(),
            self.home_set()
        )
    }

    /// The collections this service lists (for `DavError::NoHome`).
    pub fn collections(self) -> &'static str {
        match self {
            Self::CalDav => "calendars",
            Self::CardDav => "address books",
        }
    }
}

impl Service {
    /// The multiget REPORT body (RFC 4791 7.9, RFC 6352 8.7) for `paths`
    /// (absolute paths on the server).
    pub fn multiget(self, paths: &[String]) -> String {
        let (root, data) = match self {
            Self::CalDav => ("calendar-multiget", "calendar-data"),
            Self::CardDav => ("addressbook-multiget", "address-data"),
        };
        let hrefs: String = paths
            .iter()
            .map(|p| format!("<d:href>{}</d:href>", crate::xml::escape(p)))
            .collect();
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<s:{root} xmlns:d="DAV:" xmlns:s="{}"><d:prop><d:getetag/><s:{data}/></d:prop>{hrefs}</s:{root}>"#,
            self.ns()
        )
    }
}
