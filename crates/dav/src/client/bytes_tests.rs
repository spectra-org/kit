use std::sync::Arc;

use super::*;
use crate::fake::*;
use crate::http::Auth;

fn dav(s: &Arc<Server>) -> Dav {
    Dav::new(
        s.transport(),
        Some(Auth {
            user: "me".into(),
            password: PASSWORD.into(),
        }),
    )
}

/// Not UTF-8: a text body would mangle it.
const JPEG: &[u8] = &[0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10, 0x80, 0xfe];

#[spectra_rt::test]
async fn bytes_come_back_whole_with_the_sign_in() {
    let s = Arc::new(Server::default());
    s.route_bytes("GET", "/dav/photos/a.jpg", 200, JPEG);
    let base = format!("{BASE}/dav/");
    let got = dav(&s).get_bytes(&base, "photos/a.jpg", 1024).await;
    assert_eq!(got.unwrap(), JPEG);
    let log = s.log.lock().unwrap();
    assert_eq!(log[0].url, format!("{BASE}/dav/photos/a.jpg"));
    assert_eq!(log[0].max_bytes, Some(1024));
    assert!(log[0].auth.is_some());
}

#[spectra_rt::test]
async fn another_origin_is_never_asked() {
    let s = Arc::new(Server::default());
    let d = dav(&s);
    for href in [
        "https://photos.example.invalid/a.jpg",
        "http://dav.example.invalid/a.jpg",
        "//photos.example.invalid/a.jpg",
    ] {
        let e = d.get_bytes(BASE, href, 1024).await.unwrap_err();
        assert_eq!(e, DavError::Redirect, "{href}");
    }
    assert!(s.requests().is_empty());
}

#[spectra_rt::test]
async fn a_redirect_elsewhere_is_refused() {
    let s = Arc::new(Server::default());
    s.redirect("GET", "/a.jpg", "https://photos.example.invalid/a.jpg");
    let e = dav(&s).get_bytes(BASE, "/a.jpg", 1024).await.unwrap_err();
    assert_eq!(e, DavError::Redirect);
    assert_eq!(s.requests().len(), 1);
}

#[spectra_rt::test]
async fn more_than_the_cap_is_a_bad_reply_not_offline() {
    let s = Arc::new(Server::default());
    s.route_bytes("GET", "/a.jpg", 200, JPEG);
    let e = dav(&s).get_bytes(BASE, "/a.jpg", 4).await.unwrap_err();
    assert_eq!(e, DavError::BadReply);
    assert!(!e.offline());
    assert_eq!(dav(&s).get_bytes(BASE, "/a.jpg", 8).await.unwrap(), JPEG);
}

#[spectra_rt::test]
async fn a_missing_file_is_not_found() {
    let s = Arc::new(Server::default());
    let e = dav(&s).get_bytes(BASE, "/a.jpg", 8).await.unwrap_err();
    assert_eq!(e, DavError::NotFound);
}
