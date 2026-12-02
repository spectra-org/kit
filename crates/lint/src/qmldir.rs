//! Quickshell's `qs:@` URL scheme (an installed shell or app) does not resolve
//! implicit directory imports the way a plain file path does, so every
//! directory a QML file imports with `import "<dir>"` needs a qmldir that
//! lists its types (directly, or from a parent's qmldir like `motion/`).
//! An import into another repo (through a `links.txt` link, made or not) is
//! that repo's to check.

use std::collections::BTreeSet;
use std::path::Path;

use crate::walk;

/// Loaded by path (a Loader `source`), never used as a type.
const ENTRY_POINTS: &[&str] = &["Design.qml", "SharePickerMain.qml"];

/// True when a qmldir in `dir` or a parent below `top` names `file`.
fn listed(top: &Path, dir: &Path, file: &Path) -> bool {
    let mut cur = Some(dir);
    while let Some(d) = cur {
        if let Ok(text) = std::fs::read_to_string(d.join("qmldir")) {
            let rel = file.strip_prefix(d).unwrap().to_string_lossy().into_owned();
            if text.lines().any(|l| l.split_whitespace().any(|w| w == rel)) {
                return true;
            }
        }
        if d == top {
            break;
        }
        cur = d.parent();
    }
    false
}

/// Whether the repo path `rel` lies in a `links.txt` link.
fn in_link(links: &[String], rel: &str) -> bool {
    links
        .iter()
        .any(|l| rel == l || rel.starts_with(&format!("{l}/")))
}

pub fn check(root: &Path) -> Vec<String> {
    let Ok(top) = root.canonicalize() else {
        return vec![format!("{}: not found", root.display())];
    };
    let links = walk::links(&top);
    let mut problems = Vec::new();
    let mut checked = BTreeSet::new();
    for f in walk::qml(&top) {
        let text = std::fs::read_to_string(&f).unwrap_or_default();
        let from = walk::rel(&top, &f);
        for line in text.lines() {
            let Some(rest) = line.trim().strip_prefix("import \"") else {
                continue;
            };
            let target = rest.split('"').next().unwrap_or("");
            if target.ends_with(".js") || target.ends_with(".mjs") {
                continue;
            }
            let lexical = walk::normalize(&f.parent().unwrap().join(target));
            let Ok(dir) = lexical.canonicalize() else {
                if !in_link(&links, &walk::rel(&top, &lexical)) {
                    problems.push(format!("{from}: imports missing dir {target}"));
                }
                continue;
            };
            if !dir.starts_with(&top) || !checked.insert(dir.clone()) {
                continue;
            }
            let Ok(rd) = std::fs::read_dir(&dir) else {
                continue;
            };
            let mut entries: Vec<_> = rd.flatten().map(|e| e.path()).collect();
            entries.sort();
            for p in entries {
                let name = p.file_name().unwrap().to_string_lossy().into_owned();
                if ENTRY_POINTS.contains(&name.as_str()) {
                    continue;
                }
                if p.extension().is_some_and(|x| x == "qml") && !listed(&top, &dir, &p) {
                    problems.push(format!(
                        "{} is imported (e.g. by {from}) but no qmldir lists {name}: add it",
                        walk::rel(&top, &dir),
                    ));
                }
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, path: &str, text: &str) {
        let p = root.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("spectra-lint-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn an_imported_dir_needs_its_types_listed() {
        let d = tmp("qmldir");
        write(&d, "shell/a/A.qml", "import \"../b\"\nItem {}\n");
        write(&d, "shell/b/B.qml", "Item {}\n");
        let p = check(&d);
        assert_eq!(p.len(), 1, "{p:?}");
        assert!(p[0].contains("B.qml"));
        write(&d, "shell/b/qmldir", "B 1.0 B.qml\n");
        assert!(check(&d).is_empty());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn an_import_into_an_unmade_link_is_skipped() {
        let d = tmp("links");
        write(
            &d,
            "shell/a/A.qml",
            "import \"../kit/core\"\nimport \"../gone\"\n",
        );
        write(&d, "links.txt", "# head\nshell/kit kit qml\n");
        let p = check(&d);
        assert_eq!(p.len(), 1, "{p:?}");
        assert!(p[0].contains("../gone"));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
