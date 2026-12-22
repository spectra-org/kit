# spectra-portal

The XDG desktop portal's file chooser for the apps that ask for files (connect, mail), decision 188. Whichever backend the session's portal config names (Spectra Files', GTK's, KDE's) shows the dialog.

## How it works now

- `chooser::pick(conn, ask)`: `OpenFile` for `Kind::Open` (several files) and `Kind::Folder` (`directory`), `SaveFile` for `Kind::Save { name }` (`current_name`); `folder` becomes `current_folder`, `parent` the window handle; always modal. Listens for the Request's `Response` before the call (the `handle_token` names the path; an old portal's own path is listened for after). Waits until the chooser closes.
- `Picked::Uris` (the `file://` URIs as the portal sent them) or `Picked::Cancelled`; `Error::NoPortal` (nothing owns the portal's name), `Error::NoChooser` (a portal without a FileChooser), both `unavailable()` (an app shows its own dialog), else `Error::Failed`. `Display` gives the user-facing words.
- `uri::path`: a `file://` URI's path, percent-decoded (bytes, not only UTF-8); `None` for another scheme or host.
- Feature `fake`: `fake::private_bus()` (a `dbus-daemon` with no service directories and no display or session variables; `None` without one on PATH) and `fake::FakePortal` (answers `Uris`, `Cancel`, `Fail` or `Never`; `asked()` records method, parent, title, multiple, directory, name, folder).

A kit crate (117): no Spectra feature or app name in it; depends on `spectra-rt` and zbus.

## Files

- `src/lib.rs` (the portal's names, `request_path`), `src/chooser.rs` (+ `chooser/tests.rs`), `src/uri.rs`, `src/fake/bus.rs`, `src/fake/chooser.rs`.
