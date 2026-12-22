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

const CARD: &str = "BEGIN:VCARD\r\nVERSION:4.0\r\nFN:A\r\nEND:VCARD\r\n";

#[spectra_rt::test]
async fn sync_collection_gives_changes_since_the_token() {
    let s = Arc::new(Server::default());
    s.put_object("/ab/a.vcf", "\"1\"", CARD);
    s.put_object("/ab/b.vcf", "\"1\"", CARD);
    s.put_object("/other/c.vcf", "\"1\"", CARD);
    let ab = format!("{BASE}/ab/");
    let d = dav(&s);
    let first = d.sync_collection(&ab, None).await.unwrap().unwrap();
    let mut got: Vec<_> = first.changed.iter().map(|(u, _)| u.clone()).collect();
    got.sort();
    assert_eq!(
        got,
        [format!("{BASE}/ab/a.vcf"), format!("{BASE}/ab/b.vcf")]
    );
    assert!(first.removed.is_empty());
    let none = d
        .sync_collection(&ab, Some(&first.token))
        .await
        .unwrap()
        .unwrap();
    assert!(none.changed.is_empty() && none.removed.is_empty());
    assert_eq!(none.token, first.token);
    // A change and a delete.
    d.put(&format!("{ab}a.vcf"), "text/vcard", CARD, crate::Put::Force)
        .await
        .unwrap();
    d.delete(&format!("{ab}b.vcf"), None).await.unwrap();
    let next = d
        .sync_collection(&ab, Some(&first.token))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(next.changed.len(), 1);
    assert_eq!(next.changed[0].0, format!("{ab}a.vcf"));
    assert_eq!(next.removed, [format!("{ab}b.vcf")]);
    assert_ne!(next.token, first.token);
    let body = s.log.lock().unwrap().last().unwrap().body.clone().unwrap();
    assert!(body.contains("<d:sync-level>1</d:sync-level>"), "{body}");
}

#[spectra_rt::test]
async fn an_unknown_token_asks_for_a_full_sync() {
    let s = Arc::new(Server::default());
    s.put_object("/ab/a.vcf", "\"1\"", CARD);
    let r = dav(&s)
        .sync_collection(&format!("{BASE}/ab/"), Some("stale"))
        .await
        .unwrap();
    assert_eq!(r, None);
}

#[spectra_rt::test]
async fn etags_then_multiget_fetch_only_the_named() {
    let s = Arc::new(Server::default());
    s.put_object("/ab/a.vcf", "\"1\"", "BEGIN:VCARD\r\nFN:A\r\nEND:VCARD\r\n");
    s.put_object("/ab/b.vcf", "\"2\"", "BEGIN:VCARD\r\nFN:B\r\nEND:VCARD\r\n");
    let ab = format!("{BASE}/ab/");
    let d = dav(&s);
    let mut e = d.etags(&ab).await.unwrap();
    e.sort();
    assert_eq!(
        e,
        [
            (format!("{ab}a.vcf"), Some("\"1\"".to_string())),
            (format!("{ab}b.vcf"), Some("\"2\"".to_string()))
        ]
    );
    let got = d
        .multiget(Service::CardDav, &ab, &[format!("{ab}b.vcf")])
        .await
        .unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].url, format!("{ab}b.vcf"));
    assert_eq!(got[0].etag.as_deref(), Some("\"2\""));
    assert!(got[0].data.contains("FN:B"));
    let body = s.log.lock().unwrap().last().unwrap().body.clone().unwrap();
    assert!(body.contains("addressbook-multiget") && body.contains("<d:href>/ab/b.vcf</d:href>"));
    assert!(
        d.multiget(Service::CardDav, &ab, &[])
            .await
            .unwrap()
            .is_empty()
    );
}

#[test]
fn the_reply_token_is_the_multistatus_one() {
    let body = r#"<d:multistatus xmlns:d="DAV:"><d:response><d:href>/a</d:href><d:propstat><d:prop><d:sync-token>inner</d:sync-token></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response><d:sync-token>outer</d:sync-token></d:multistatus>"#;
    assert_eq!(crate::xml::sync_token(body).as_deref(), Some("outer"));
    assert_eq!(
        crate::xml::sync_token("<d:multistatus xmlns:d=\"DAV:\"/>"),
        None
    );
}
