// Real requests, but only to a listener on 127.0.0.1.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;

use super::*;

fn proxied() -> bool {
    ureq::Proxy::try_from_env().is_some()
}

/// Answers one request with `response`; sends the raw request back.
fn serve(response: impl Into<Vec<u8>>) -> (String, mpsc::Receiver<String>) {
    let response: Vec<u8> = response.into();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut buf = [0; 4096];
        loop {
            let text = String::from_utf8_lossy(&request).to_string();
            if let Some(end) = text.find("\r\n\r\n") {
                let len = text
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length: ")
                            .map(|v| v.trim().parse::<usize>().unwrap())
                    })
                    .unwrap_or(0);
                if request.len() >= end + 4 + len {
                    break;
                }
            }
            match stream.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => request.extend_from_slice(&buf[..n]),
            }
        }
        tx.send(String::from_utf8_lossy(&request).to_string())
            .unwrap();
        stream.write_all(&response).unwrap();
    });
    (format!("http://127.0.0.1:{port}/dav/"), rx)
}

fn reply(status: &str, headers: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

#[spectra_rt::test]
async fn propfind_goes_out_with_depth_auth_and_body() {
    if proxied() {
        return;
    }
    let (url, rx) = serve(reply(
        "207 Multi-Status",
        "ETag: \"e1\"\r\n",
        "<multistatus/>",
    ));
    let auth = Auth {
        user: "me".into(),
        password: "fake-app-password".into(),
    };
    let req = Request::new("PROPFIND", url)
        .xml("1", "<propfind/>")
        .auth(Some(&auth));
    let resp = system_transport("Spectra test")(req).await.unwrap();
    assert_eq!(resp.status, 207);
    assert_eq!(resp.etag.as_deref(), Some("\"e1\""));
    assert_eq!(resp.body, "<multistatus/>");
    let raw = rx.recv().unwrap();
    assert!(raw.starts_with("PROPFIND /dav/ HTTP/1.1\r\n"), "{raw}");
    let lower = raw.to_ascii_lowercase();
    assert!(lower.contains("\r\ndepth: 1\r\n"), "{raw}");
    assert!(lower.contains("\r\nauthorization: basic bwu6zmfrzs1hchatcgfzc3dvcmq=\r\n"));
    assert!(raw.ends_with("<propfind/>"));
}

#[spectra_rt::test]
async fn put_goes_out_with_its_conditions() {
    if proxied() {
        return;
    }
    let (url, rx) = serve(reply("204 No Content", "ETag: \"e2\"\r\n", ""));
    let mut req = Request::new("PUT", format!("{url}a.ics"));
    req.content_type = Some("text/calendar; charset=utf-8");
    req.body = Some("BEGIN:VCALENDAR".into());
    req.if_match = Some("\"e1\"".into());
    let resp = system_transport("Spectra test")(req).await.unwrap();
    assert_eq!(resp.etag.as_deref(), Some("\"e2\""));
    let lower = rx.recv().unwrap().to_ascii_lowercase();
    assert!(lower.starts_with("put /dav/a.ics "), "{lower}");
    assert!(lower.contains("\r\nif-match: \"e1\"\r\n"), "{lower}");
    assert!(!lower.contains("if-none-match"));
    let (url, rx) = serve(reply("201 Created", "", ""));
    let mut req = Request::new("PUT", url);
    req.if_none_match = true;
    system_transport("Spectra test")(req).await.unwrap();
    let lower = rx.recv().unwrap().to_ascii_lowercase();
    assert!(lower.contains("\r\nif-none-match: *\r\n"), "{lower}");
}

#[spectra_rt::test]
async fn statuses_and_redirects_come_back_as_responses() {
    if proxied() {
        return;
    }
    let (url, _rx) = serve(reply("301 Moved", "Location: /remote.php/dav/\r\n", ""));
    let resp = system_transport("Spectra test")(Request::new("PROPFIND", url))
        .await
        .unwrap();
    assert_eq!(resp.status, 301);
    assert_eq!(resp.location.as_deref(), Some("/remote.php/dav/"));
    let (url, _rx) = serve(reply("401 Unauthorized", "", "no"));
    let resp = system_transport("Spectra test")(Request::new("REPORT", url))
        .await
        .unwrap();
    assert_eq!(resp.status, 401);
}

#[spectra_rt::test]
async fn refused_connection_is_a_network_error() {
    if proxied() {
        return;
    }
    let port = {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let err =
        system_transport("Spectra test")(Request::new("GET", format!("http://127.0.0.1:{port}/")))
            .await
            .unwrap_err();
    assert_eq!(err, NetError::Network("connection error"));
}

#[test]
fn auth_debug_hides_the_password() {
    let a = Auth {
        user: "me".into(),
        password: "fake-app-password".into(),
    };
    assert!(!format!("{a:?}").contains("fake-app-password"));
}

#[spectra_rt::test]
async fn bytes_are_read_as_bytes_up_to_their_limit() {
    if proxied() {
        return;
    }
    let image = [0xff, 0xd8, 0x80, 0xfe, 0x00, 0x01];
    let raw = || {
        let head = reply("200 OK", "", "").replace("Content-Length: 0", "Content-Length: 6");
        let mut v = head.into_bytes();
        v.extend_from_slice(&image);
        v
    };
    let (url, _rx) = serve(raw());
    let mut req = Request::new("GET", url);
    req.max_bytes = Some(6);
    let resp = system_transport("Spectra test")(req).await.unwrap();
    assert_eq!(resp.bytes, image);
    assert!(resp.body.is_empty());
    let (url, _rx) = serve(raw());
    let mut req = Request::new("GET", url);
    req.max_bytes = Some(5);
    let err = system_transport("Spectra test")(req).await.unwrap_err();
    assert_eq!(err, NetError::Network(TOO_LARGE));
}
