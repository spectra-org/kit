//! Every app window can be closed on a floating desktop (179 WC1): on KDE or
//! GNOME `AppWindow` draws no title bar (`decorations: auto`), so the
//! window's own tree must hold a `WindowControls`. A file that instantiates
//! `AppWindow` passes when `WindowControls` is in it or in a QML type it uses
//! (found by file name in the repo, followed through the types those use), or
//! when it sets `decorations: "system"` (the desktop's title bar, always).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::allow::{Allow, FILE};
use crate::walk;

/// The words in `text` (comments left out) that start an object: `Name {`.
fn objects(text: &str) -> Vec<String> {
    let code: Vec<&str> = text
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect();
    let code = code.join("\n");
    let b = code.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_uppercase()
            && (i == 0
                || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_' || b[i - 1] == b'.'))
        {
            let mut j = i;
            while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_') {
                j += 1;
            }
            if code[j..].trim_start().starts_with('{') {
                out.push(code[i..j].to_string());
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

fn system_only(text: &str) -> bool {
    text.lines().any(|l| {
        let l = l.split("//").next().unwrap_or("").replace(' ', "");
        l == "decorations:\"system\""
    })
}

pub fn check(root: &Path, allow: &Allow) -> Vec<String> {
    let files: Vec<_> = walk::qml(root);
    let mut by_type: BTreeMap<String, String> = BTreeMap::new();
    let mut text: BTreeMap<String, String> = BTreeMap::new();
    for f in &files {
        let rel = walk::rel(root, f);
        if let Some(stem) = f.file_stem().and_then(|s| s.to_str()) {
            by_type.insert(stem.to_string(), rel.clone());
        }
        text.insert(rel, std::fs::read_to_string(f).unwrap_or_default());
    }
    let mut bad = Vec::new();
    for (rel, t) in &text {
        let stem = Path::new(rel)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        if stem == "AppWindow" || !objects(t).iter().any(|o| o == "AppWindow") {
            continue;
        }
        let mut seen = BTreeSet::from([rel.clone()]);
        let mut todo = vec![rel.clone()];
        let mut found = system_only(t);
        while let Some(r) = todo.pop().filter(|_| !found) {
            let t = &text[&r];
            let used = objects(t);
            if used.iter().any(|o| o == "WindowControls") {
                found = true;
                break;
            }
            for o in used {
                if let Some(next) = by_type.get(&o).filter(|n| seen.insert((*n).clone())) {
                    todo.push(next.clone());
                }
            }
        }
        let allowed = allow.window.iter().any(|(p, _)| p == rel);
        if found && allowed {
            bad.push(format!(
                "{rel}: needs no exception any more; drop its window line from {FILE}"
            ));
        } else if !found && !allowed {
            bad.push(format!(
                "{rel}: an AppWindow without a WindowControls in its tree: on KDE and GNOME it has no title bar and cannot be moved, minimized, maximized or closed (put WindowControls and a WindowDragArea in its header, set decorations: \"system\", or a window line in {FILE}) (179 WC1)"
            ));
        }
    }
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("spectra-lint-window-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for (p, t) in files {
            let f = d.join(p);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, t).unwrap();
        }
        d
    }

    #[test]
    fn finds_objects_not_properties() {
        assert_eq!(
            objects("AppWindow {\n x: Foo.bar\n Row { WindowControls {} }\n// Hidden {"),
            ["AppWindow", "Row", "WindowControls"]
        );
        assert!(objects("property var x: Look.AppWindow {").is_empty());
    }

    #[test]
    fn the_controls_may_sit_in_a_type_the_window_uses() {
        let d = repo(
            "nested",
            &[
                ("shell/Win.qml", "AppWindow {\n View {}\n}\n"),
                ("shell/View.qml", "Item {\n Header {}\n}\n"),
                ("shell/Header.qml", "Row {\n WindowControls {}\n}\n"),
            ],
        );
        assert!(check(&d, &Allow::default()).is_empty());
    }

    #[test]
    fn a_window_without_controls_fails_unless_it_is_system() {
        let d = repo(
            "missing",
            &[
                ("shell/Win.qml", "AppWindow {\n View {}\n}\n"),
                ("shell/View.qml", "Item {}\n"),
                (
                    "shell/Sys.qml",
                    "AppWindow {\n decorations: \"system\"\n}\n",
                ),
            ],
        );
        let bad = check(&d, &Allow::default());
        assert_eq!(bad.len(), 1, "{bad:?}");
        assert!(bad[0].starts_with("shell/Win.qml"));
    }
}
