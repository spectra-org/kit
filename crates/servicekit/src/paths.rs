//! Where an app keeps things:
//! - socket: `<SPECTRA_SOCKET>-<name>` when `SPECTRA_SOCKET` is set (test
//!   instances never meet the user's), else `$XDG_RUNTIME_DIR/spectra-<name>.sock`
//! - state: `$XDG_STATE_HOME/spectra/<name>`, else `~/.local/state/spectra/<name>`

use std::path::PathBuf;

use crate::App;
use crate::env::{Env, set};

/// `<SPECTRA_SOCKET><suffix>` when set, else `$XDG_RUNTIME_DIR/<name>`.
pub fn beside_spectra_socket(env: Env, suffix: &str, name: &str) -> Option<PathBuf> {
    if let Some(mut s) = set(env, "SPECTRA_SOCKET") {
        s.push(suffix);
        return Some(s.into());
    }
    set(env, "XDG_RUNTIME_DIR").map(|r| PathBuf::from(r).join(name))
}

/// `$XDG_CONFIG_HOME/spectra` (or `~/.config/spectra`).
pub fn config_dir(env: Env) -> Option<PathBuf> {
    let base = match set(env, "XDG_CONFIG_HOME") {
        Some(x) => PathBuf::from(x),
        None => PathBuf::from(set(env, "HOME")?).join(".config"),
    };
    Some(base.join("spectra"))
}

/// Spectra's own config file: `SPECTRA_CONFIG`, else `config.toml` in `config_dir`.
pub fn spectra_config(env: Env) -> Option<PathBuf> {
    set(env, "SPECTRA_CONFIG")
        .map(PathBuf::from)
        .or_else(|| config_dir(env).map(|d| d.join("config.toml")))
}

impl App {
    /// The service's socket; `None` without `XDG_RUNTIME_DIR` (and no `SPECTRA_SOCKET`).
    pub fn socket(&self, env: Env) -> Option<PathBuf> {
        beside_spectra_socket(
            env,
            &format!("-{}", self.name),
            &format!("spectra-{}.sock", self.name),
        )
    }

    /// `$XDG_STATE_HOME/spectra/<name>` (or `~/.local/state/…`).
    pub fn state_dir(&self, env: Env) -> Option<PathBuf> {
        let base = match set(env, "XDG_STATE_HOME") {
            Some(x) => PathBuf::from(x),
            None => PathBuf::from(set(env, "HOME")?).join(".local/state"),
        };
        Some(base.join("spectra").join(self.name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::TEST as APP;
    use crate::env::with;

    #[test]
    fn socket_beside_spectra_socket_else_runtime() {
        let e = with(&[
            ("SPECTRA_SOCKET", "/tmp/x/s"),
            ("XDG_RUNTIME_DIR", "/run/user/1"),
        ]);
        assert_eq!(APP.socket(&e), Some("/tmp/x/s-home".into()));
        let e = with(&[("SPECTRA_SOCKET", ""), ("XDG_RUNTIME_DIR", "/run/user/1")]);
        assert_eq!(APP.socket(&e), Some("/run/user/1/spectra-home.sock".into()));
        assert_eq!(APP.socket(&with(&[])), None);
    }

    #[test]
    fn state_and_config_dirs() {
        let e = with(&[("HOME", "/h")]);
        assert_eq!(
            APP.state_dir(&e),
            Some("/h/.local/state/spectra/home".into())
        );
        assert_eq!(
            spectra_config(&e),
            Some("/h/.config/spectra/config.toml".into())
        );
        let e = with(&[
            ("HOME", "/h"),
            ("XDG_STATE_HOME", "/s"),
            ("XDG_CONFIG_HOME", "/c"),
            ("SPECTRA_CONFIG", "/t/c.toml"),
        ]);
        assert_eq!(APP.state_dir(&e), Some("/s/spectra/home".into()));
        assert_eq!(config_dir(&e), Some("/c/spectra".into()));
        assert_eq!(spectra_config(&e), Some("/t/c.toml".into()));
        assert_eq!(APP.state_dir(&with(&[])), None);
    }
}
