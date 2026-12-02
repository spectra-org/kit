//! Whether an optional app is on: a config that sets
//! `enable` decides; without it, the app is on where it is installed (its
//! service binary is there), with or without an account. A fresh install
//! then opens the app's Add account instead of nothing; an app not
//! installed (home-manager's `programs.spectra.<app>.enable = false`) stays
//! off without a word.

use std::path::Path;

/// `bin` is an executable file: a path as given, or a bare name on `PATH`.
pub fn installed(bin: &Path) -> bool {
    if bin.components().count() > 1 {
        return is_exe(bin);
    }
    std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| is_exe(&d.join(bin))))
}

fn is_exe(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

/// The app's `enable` by the rule above.
pub fn on(enable: bool, enable_set: bool, bin: &Path) -> bool {
    if enable_set {
        enable
    } else {
        enable || installed(bin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn set_decides_else_installed() {
        let d = tempfile::tempdir().unwrap();
        let bin = d.path().join("spectra-x");
        assert!(!on(false, false, &bin));
        std::fs::write(&bin, "#!/bin/sh\n").unwrap();
        assert!(!installed(&bin), "not executable");
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(on(false, false, &bin), "installed: on");
        assert!(!on(false, true, &bin), "the config says off");
        assert!(on(true, true, Path::new("/nonexistent/x")));
        assert!(on(true, false, Path::new("/nonexistent/x")));
        assert!(!installed(Path::new("spectra-surely-not-on-path-x")));
    }
}
