//! The tree checks of a Spectra repo (145), run on what the repo itself has:
//! files reached through a link (another repo's QML, `links.txt`) are that
//! repo's to check. Each check returns its problems, one line each; none is
//! clean. Exceptions live in `tools/arch-allow.txt` (a ratchet: it may only
//! shrink).

pub mod allow;
pub mod imports;
pub mod pins;
pub mod qmldir;
pub mod scroll;
pub mod size;
pub mod walk;
pub mod window;

use std::path::Path;

/// Every check on the repo at `root`.
pub fn check(root: &Path) -> Vec<String> {
    let allow = allow::Allow::read(root);
    let mut out = Vec::new();
    out.extend(qmldir::check(root));
    out.extend(scroll::check(root, &allow));
    out.extend(size::check(root, &allow));
    out.extend(imports::check(root, &allow));
    out.extend(window::check(root, &allow));
    out.extend(pins::check(root));
    out
}

/// Panics with the problems, `hint` first (for a test).
pub fn assert_clean(problems: Vec<String>, hint: &str) {
    assert!(problems.is_empty(), "{hint}\n{}", problems.join("\n"));
}
