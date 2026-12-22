# crates/dav: notes for agents
Read the root AGENTS.md first; this file adds the rules for crates/dav. Tier: stable.

## Rules
- `spectra-dav` (186): WebDAV transport, multistatus, discovery and writes for CalDAV and CardDAV apps. A kit crate (117): no app or feature in it. iCalendar, vCard, calendar or contact rules stay in the apps; a property only one app asks for goes in that app's request body, not here.
- Privacy: errors and logs carry kinds only, never a URL, a server's text or a secret; `Auth`'s `Debug` hides the password.
- The password goes only to the origin of the account's address: redirects to another origin are refused, hrefs from another origin resolve to `None`.
- Tests never reach a real server: the `fake` server, or a listener on 127.0.0.1 (`http/tests.rs`).

## Gotchas
- `DavError::kind()` strings reach the apps' state and QML (`no_calendars`): renaming one changes their protocol.
- The fake decides the REPORT's data property from the request body (`address-data` means CardDAV).

## Live test
1. `cargo test -p spectra-dav --all-features`.
2. In each dependent (calendar): its tests and its live test against a local radicale, with this checkout patched in (a git-ignored `.cargo/config.toml`).
