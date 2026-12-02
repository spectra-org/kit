//! Which files a repo's checks see: its own, never through a link.

use std::path::{Path, PathBuf};

/// Top folders that hold no shipped source: probes, docs, Nix, build output.
const SKIP_TOP: &[&str] = &["tools", "docs", "nix", "target", "node_modules"];

/// Every file under `dir`; dot entries, `target`, `node_modules` and links skipped.
pub fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        let Ok(t) = e.file_type() else { continue };
        if t.is_symlink() {
            continue;
        }
        if t.is_dir() {
            files(&e.path(), out);
        } else {
            out.push(e.path());
        }
    }
}

/// The repo's source files: every top folder but tools/, docs/, nix/ (and dot
/// folders), sorted.
pub fn sources(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(root) else {
        return out;
    };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let is_dir = e.file_type().is_ok_and(|t| t.is_dir());
        if is_dir && !name.starts_with('.') && !SKIP_TOP.contains(&name.as_str()) {
            files(&e.path(), &mut out);
        }
    }
    out.sort();
    out
}

/// The repo's QML files.
pub fn qml(root: &Path) -> Vec<PathBuf> {
    sources(root)
        .into_iter()
        .filter(|p| p.extension().is_some_and(|x| x == "qml"))
        .collect()
}

/// `p` relative to `root`, with `/`.
pub fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

/// The paths `links.txt` lists: links into another repo (git-ignored, made by
/// tools/kit-link; absent in a plain clone or a Nix source).
pub fn links(root: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(root.join("links.txt")).unwrap_or_default();
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_string)
        .collect()
}

/// `path` with `.` and `..` resolved lexically (no file system).
pub fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}
