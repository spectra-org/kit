//! File sizes (079): a source file (Rust without its tests, QML, JS) has at
//! most `MAX` lines; a `size` line in arch-allow.txt lets one be bigger, but
//! it may not grow, and the line goes once the file shrank.

use std::path::Path;

use crate::allow::{Allow, FILE};
use crate::walk;

pub const MAX: usize = 500;

fn is_test(rel: &str) -> bool {
    rel.contains("/tests/")
        || rel.ends_with("/tests.rs")
        || rel.ends_with("_tests.rs")
        || rel.contains("/fixtures/")
}

/// Lines that count: a Rust file up to its `#[cfg(test)]` module.
fn size(path: &Path, text: &str) -> usize {
    if path.extension().is_some_and(|e| e == "rs") {
        return text
            .lines()
            .take_while(|l| !l.starts_with("#[cfg(test)]"))
            .count();
    }
    text.lines().count()
}

/// (repo path, file) of every source the size and import checks read; tests
/// and vendored code (fzf.js) left out.
pub fn sources(root: &Path) -> Vec<(String, std::path::PathBuf)> {
    walk::sources(root)
        .into_iter()
        .filter(|p| {
            p.extension()
                .is_some_and(|e| e == "rs" || e == "qml" || e == "js")
        })
        .map(|p| (walk::rel(root, &p), p))
        .filter(|(r, _)| !is_test(r) && !r.ends_with("/fzf.js"))
        .collect()
}

pub fn check(root: &Path, allow: &Allow) -> Vec<String> {
    let mut bad = Vec::new();
    let mut seen = Vec::new();
    for (r, p) in sources(root) {
        let n = size(&p, &std::fs::read_to_string(&p).unwrap_or_default());
        match allow.size.get(&r) {
            Some(&max) => {
                seen.push(r.clone());
                if n > max {
                    bad.push(format!("{r}: {n} lines, grew past its allowed {max}"));
                } else if n <= MAX {
                    bad.push(format!("{r}: {n} lines now; remove it from {FILE}"));
                } else if n < max {
                    bad.push(format!("{r}: {n} lines now; lower it to {n} in {FILE}"));
                }
            }
            None if n > MAX => bad.push(format!(
                "{r}: {n} lines (max {MAX}): split it into a folder by concern"
            )),
            None => {}
        }
    }
    for r in allow.size.keys() {
        if !seen.contains(r) {
            bad.push(format!("{r}: listed but gone; remove it from {FILE}"));
        }
    }
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_tests_do_not_count() {
        let t = "a\nb\n#[cfg(test)]\nmod tests {}\n";
        assert_eq!(size(Path::new("x.rs"), t), 2);
        assert_eq!(size(Path::new("x.qml"), t), 4);
    }
}
