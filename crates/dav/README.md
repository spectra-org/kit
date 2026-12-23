# spectra-dav

WebDAV for the apps that sync over CalDAV (calendar) and CardDAV (contacts), decision 186. What the collections hold (iCalendar, vCard) stays in each app.

## How it works now

- `http`: the transport port (`Transport`: a `Request` in, a `Response` or a `NetError` out) and its ureq adapter `system_transport(user_agent)` (blocking pool, 30 s, PROPFIND/REPORT allowed, redirects returned, not followed); a `Request` with `max_bytes` gets its reply as `Response::bytes`, at most that many (more: `NetError::Network(TOO_LARGE)`); `Auth` (basic; `Debug` hides the password); `NetError` carries our own words only, never the URL
- `xml`: the `multistatus` reader (namespace-aware; `DavResponse` with its 2xx props, hrefs, child names and CalDAV `comp` names), the namespaces (DAV, CalDAV, CardDAV, CalendarServer, Apple, ownCloud, Nextcloud), `PROPFIND_PRINCIPAL`, `PROPFIND_DISPLAYNAME`, `escape`
- `client::Dav`: `send` (same-origin redirects only, so the password never leaves the origin; 2xx is Ok, 401/403/404/412 their `DavError`), `propfind`, `report`, `discover(url, Service)` (current-user-principal at the address, else at the service's `.well-known` path, then the home set), `display_name`, `put(url, content_type, body, Put::Create|Over(etag)|Force)`, `delete(url, etag)` (gone counts as done), `get_bytes(base, href, limit)` (a file's bytes, e.g. a photo a vCard links to: only on `base`'s origin, a link or redirect elsewhere is `Redirect` with nothing sent; over `limit` is `BadReply`, not offline), `writable` (current-user-privilege-set)
- `service::Service`: `CalDav` or `CardDav`: well-known path, namespace, home-set property, the REPORT's data property
- `error::DavError`: kinds only (`kind()` for state: `auth`, `no_calendars`, `no_address_books`, …), never a URL, server text or secret
- `url`: `origin`, `resolve` (refuses another origin, also as `//host/…`), `last_segment`, `same_principal`, `principal_url`
- Feature `fake`: `fake::Server`, canned replies by method and path (`route_bytes` for binary ones; a bytes request over its cap fails as the transport does) plus objects that PUT, DELETE, GET and REPORT work on with ETags; `home_set`, `principal`, `report` replies; password `fake-pw` at `https://dav.example.invalid`
- Feature `login-v2`: `login::post`, the transport as Nextcloud Login Flow v2's HTTP port (`spectra-accounts`)
- `client/sync.rs`: `sync_collection(url, token)` (RFC 6578; `Ok(None)` when the server forgot the token: sync again without one), `etags(url)` (members and ETags, for servers without sync tokens), `multiget(service, url, urls)` (`Object`: url, etag, data); the fake answers all three (its tokens are `fake-sync-<n>`, every write logged)
- Used by the calendar and contacts apps.

A kit crate (117): no Spectra feature or app name in it; depends on `spectra-rt` (and `spectra-accounts` with `login-v2`).

## Files

- `src/http.rs` (+ `http/tests.rs`), `src/xml.rs` (+ `xml/tests.rs`), `src/client.rs` (+ `client/tests.rs`, `client/bytes.rs`, `client/bytes_tests.rs`, `client/sync.rs`, `client/sync_tests.rs`), `src/service.rs`, `src/error.rs`, `src/url.rs`, `src/fake.rs` (+ `fake/sync.rs`), `src/login.rs`.
