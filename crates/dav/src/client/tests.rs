use std::sync::Arc;

use super::*;
use crate::fake::*;
use crate::http::NetError;
use crate::url::{last_segment, principal_url, same_principal};

fn dav(s: &Arc<Server>) -> Dav {
    Dav::new(
        s.transport(),
        Some(Auth {
            user: "me".into(),
            password: PASSWORD.into(),
        }),
    )
}

/// A Nextcloud-shaped server: both well-known paths lead to its DAV root,
/// the principal names a calendar and an address book home.
fn nextcloud() -> Arc<Server> {
    let s = Arc::new(Server::default());
    let p = "/remote.php/dav/principals/users/me/";
    s.redirect("PROPFIND", "/.well-known/caldav", "/remote.php/dav/");
    s.redirect("PROPFIND", "/.well-known/carddav", "/remote.php/dav/");
    s.route(
        "PROPFIND",
        "/remote.php/dav/",
        207,
        &principal("/remote.php/dav/", p),
    );
    s
}

fn with_home(s: &Arc<Server>, service: Service, home: &str) {
    let p = "/remote.php/dav/principals/users/me/";
    s.route("PROPFIND", p, 207, &home_set(service, p, home));
}

#[test]
fn urls() {
    assert_eq!(origin("https://a.b:8443/x/y"), Some("https://a.b:8443"));
    assert_eq!(origin("http://127.0.0.1"), Some("http://127.0.0.1"));
    assert_eq!(
        resolve("https://a.b/dav/x/", "/dav/y/").as_deref(),
        Some("https://a.b/dav/y/")
    );
    assert_eq!(
        resolve("https://a.b/dav/x/", "y.ics").as_deref(),
        Some("https://a.b/dav/x/y.ics")
    );
    assert_eq!(
        resolve("https://a.b", "y/").as_deref(),
        Some("https://a.b/y/")
    );
    assert_eq!(resolve("https://a.b/dav/", "https://evil.example/x"), None);
    assert_eq!(resolve("https://a.b/dav/", "http://a.b/x"), None);
    assert_eq!(resolve("https://a.b/dav/", "//evil.example/x"), None);
    assert_eq!(
        resolve("https://a.b/dav/", "//a.b/x").as_deref(),
        Some("https://a.b/x")
    );
    assert_eq!(last_segment("https://a.b/c/personal/"), "personal");
}

#[test]
fn principals_compare_by_path() {
    let me = "https://a.b/remote.php/dav/principals/users/me/";
    assert!(same_principal(me, "principals/users/me"));
    assert!(same_principal(me, "/remote.php/dav/principals/users/me"));
    assert!(same_principal(me, "principal:principals/users/me/"));
    assert!(same_principal("principals/users/me", me));
    assert!(!same_principal(me, "principals/users/anna"));
    // Not on a segment boundary.
    assert!(!same_principal(me, "users/xme"));
    assert!(!same_principal(me, "s/me"));
    assert!(!same_principal(me, ""));
    assert_eq!(
        principal_url(me, "principals/users/anna").as_deref(),
        Some("https://a.b/remote.php/dav/principals/users/anna/")
    );
    assert_eq!(
        principal_url(me, "/remote.php/dav/principals/users/anna/").as_deref(),
        Some("https://a.b/remote.php/dav/principals/users/anna/")
    );
    assert_eq!(principal_url(me, "https://evil.example/p/"), None);
    assert_eq!(
        principal_url("https://a.b/dav/me/", "anna/").as_deref(),
        Some("https://a.b/anna/")
    );
}

#[spectra_rt::test]
async fn discovers_each_service_via_its_well_known_path() {
    for (service, home, wk) in [
        (Service::CalDav, "/remote.php/dav/calendars/me/", "caldav"),
        (
            Service::CardDav,
            "/remote.php/dav/addressbooks/users/me/",
            "carddav",
        ),
    ] {
        let s = nextcloud();
        with_home(&s, service, home);
        let h = dav(&s).discover(BASE, service).await.unwrap();
        assert_eq!(h.home, format!("{BASE}{home}"));
        assert_eq!(
            h.principal,
            format!("{BASE}/remote.php/dav/principals/users/me/")
        );
        let paths: Vec<String> = s.requests().into_iter().map(|(_, u)| u).collect();
        assert_eq!(paths[1], format!("{BASE}/.well-known/{wk}"));
        assert_eq!(paths.len(), 4);
        let body = s.log.lock().unwrap()[3].body.clone().unwrap();
        assert!(body.contains(service.home_set()) && body.contains(service.ns()));
    }
}

#[spectra_rt::test]
async fn a_principal_without_the_services_home_finds_none() {
    let s = nextcloud();
    with_home(&s, Service::CalDav, "/remote.php/dav/calendars/me/");
    let e = dav(&s).discover(BASE, Service::CardDav).await.unwrap_err();
    assert_eq!(e, DavError::NoHome(Service::CardDav));
    assert_eq!(e.kind(), "no_address_books");
    assert_eq!(e.to_string(), "no address books found at the account url");
    let empty = Arc::new(Server::default());
    let e = dav(&empty)
        .discover(BASE, Service::CalDav)
        .await
        .unwrap_err();
    assert_eq!(e.kind(), "no_calendars");
}

#[spectra_rt::test]
async fn errors_by_kind() {
    let s = nextcloud();
    let wrong = Dav::new(
        s.transport(),
        Some(Auth {
            user: "me".into(),
            password: "wrong".into(),
        }),
    );
    let e = wrong.discover(BASE, Service::CalDav).await.unwrap_err();
    assert_eq!(e, DavError::Auth);
    *s.offline.lock().unwrap() = true;
    let e = dav(&s).discover(BASE, Service::CalDav).await.unwrap_err();
    assert!(e.offline());
    assert_eq!(e.kind(), "network");
    assert_eq!(DavError::Net(NetError::Timeout).kind(), "timeout");
    *s.offline.lock().unwrap() = false;
    s.route("PROPFIND", "/h/", 207, "<not xml");
    let e = dav(&s).propfind(&format!("{BASE}/h/"), "1", "<x/>").await;
    assert_eq!(e.unwrap_err(), DavError::BadReply);
}

#[spectra_rt::test]
async fn put_and_delete_with_preconditions() {
    let s = Arc::new(Server::default());
    let url = format!("{BASE}/c/u.vcf");
    let d = dav(&s);
    let vcard = "text/vcard; charset=utf-8";
    let e1 = d
        .put(&url, vcard, "ONE", Put::Create)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(s.object("/c/u.vcf").unwrap().1, "ONE");
    {
        let log = s.log.lock().unwrap();
        let r = log.last().unwrap();
        assert!(r.if_none_match && r.if_match.is_none());
        assert_eq!(r.content_type, Some(vcard));
    }
    let e = d.put(&url, vcard, "TWO", Put::Create).await.unwrap_err();
    assert_eq!(e, DavError::Conflict);
    let e2 = d.put(&url, vcard, "TWO", Put::Over(e1.clone())).await;
    let e2 = e2.unwrap().unwrap();
    assert_ne!(e1, e2);
    let e = d
        .put(&url, vcard, "THREE", Put::Over(e1))
        .await
        .unwrap_err();
    assert_eq!(e, DavError::Conflict);
    let e3 = d
        .put(&url, vcard, "FOUR", Put::Force)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        d.delete(&url, Some(&e2)).await.unwrap_err(),
        DavError::Conflict
    );
    d.delete(&url, Some(&e3)).await.unwrap();
    assert!(s.object("/c/u.vcf").is_none());
    // Gone already: fine.
    d.delete(&url, None).await.unwrap();
    s.read_only.lock().unwrap().push("/ro/".into());
    let e = d
        .put(&format!("{BASE}/ro/x.vcf"), vcard, "X", Put::Create)
        .await;
    assert_eq!(e.unwrap_err(), DavError::Forbidden);
}

#[spectra_rt::test]
async fn the_fakes_report_answers_in_the_asked_services_property() {
    let s = Arc::new(Server::default());
    s.put_object(
        "/ab/a.vcf",
        "\"e1\"",
        "BEGIN:VCARD\r\nFN:A & B\r\nEND:VCARD\r\n",
    );
    let body = r#"<c:addressbook-query xmlns:d="DAV:" xmlns:c="urn:ietf:params:xml:ns:carddav"><d:prop><d:getetag/><c:address-data/></d:prop></c:addressbook-query>"#;
    let (_, r) = dav(&s)
        .report(&format!("{BASE}/ab/"), "1", body)
        .await
        .unwrap();
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].text(DAV, "getetag").as_deref(), Some("\"e1\""));
    let data = &r[0].prop(crate::xml::CARDDAV, "address-data").unwrap().text;
    assert!(data.contains("FN:A & B"));
}

#[spectra_rt::test]
async fn privileges_decide_writable() {
    let props = |privs: &str| {
        let p: String = privs
            .split(',')
            .map(|p| format!("<d:privilege><d:{p}/></d:privilege>"))
            .collect();
        format!(
            r#"<d:multistatus xmlns:d="DAV:"><d:response><d:href>/h/</d:href><d:propstat><d:prop><d:current-user-privilege-set>{p}</d:current-user-privilege-set></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"#
        )
    };
    for (privs, w) in [
        ("read,write", true),
        ("read", false),
        ("read,write-content", true),
        ("all", true),
        ("read,write-properties", false),
    ] {
        let r = crate::xml::multistatus(&props(privs)).unwrap();
        assert_eq!(writable(&r[0]), w, "{privs}");
    }
    let none = crate::xml::multistatus(&principal("/h/", "/p/")).unwrap();
    assert!(writable(&none[0]));
}

#[spectra_rt::test]
async fn cross_origin_redirect_is_refused() {
    let s = Arc::new(Server::default());
    s.redirect("PROPFIND", "", "https://evil.example/dav/");
    let e = dav(&s).discover(BASE, Service::CalDav).await.unwrap_err();
    assert_eq!(e, DavError::Redirect);
    assert!(s.requests().iter().all(|(_, u)| u.starts_with(BASE)));
}
