//! The XDG desktop portal for apps (shell decision 188): its file chooser
//! (`chooser`: open files, pick a folder, save under a suggested name) and
//! its `file://` URIs as paths (`uri`). Whichever backend the session's
//! portal config names (Spectra Files', GTK's, KDE's) shows the dialog.
//! Feature `fake`: a fake portal on a private bus for tests.

pub mod chooser;
pub mod uri;

#[cfg(any(test, feature = "fake"))]
pub mod fake;

pub use chooser::{Ask, Error, Kind, Picked, pick};

pub const NAME: &str = "org.freedesktop.portal.Desktop";
pub const PATH: &str = "/org/freedesktop/portal/desktop";
pub const CHOOSER: &str = "org.freedesktop.portal.FileChooser";
pub const REQUEST: &str = "org.freedesktop.portal.Request";

/// The Request object a call with `token` gets (the portal's documented
/// path), so the `Response` is listened for before the call is made.
pub fn request_path(unique_name: &str, token: &str) -> String {
    let sender = unique_name.trim_start_matches(':').replace('.', "_");
    format!("{PATH}/request/{sender}/{token}")
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_request_path_follows_the_sender() {
        assert_eq!(
            super::request_path(":1.42", "t_1"),
            "/org/freedesktop/portal/desktop/request/1_42/t_1"
        );
    }
}
