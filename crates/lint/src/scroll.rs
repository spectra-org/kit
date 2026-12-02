//! Every scroll view uses the shared wheel behaviour (091): a QML file may
//! declare a raw Flickable, ListView or GridView only together with a
//! `WheelScroll` for it. Use the blocks `StyledFlickable` / `StyledListView`
//! (they carry one), or declare `WheelScroll { view: … }` inside the view. A
//! view that must keep Qt's own wheel is a `scroll` line in arch-allow.txt.

use std::path::Path;

use crate::allow::{Allow, FILE};
use crate::walk;

/// How often `word {` starts an object in `code` (a whole word: not
/// `StyledFlickable {`).
fn objects(code: &str, word: &str) -> usize {
    let mut n = 0;
    let mut rest = code;
    while let Some(i) = rest.find(word) {
        let before = rest[..i].chars().next_back();
        let after = rest[i + word.len()..].trim_start();
        let whole = !before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.');
        if whole && after.starts_with('{') {
            n += 1;
        }
        rest = &rest[i + word.len()..];
    }
    n
}

/// (raw views, WheelScrolls) in one QML text, comments left out.
pub fn counts(text: &str) -> (usize, usize) {
    let code: String = text
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n");
    let views = ["Flickable", "ListView", "GridView"]
        .iter()
        .map(|w| objects(&code, w))
        .sum();
    (views, objects(&code, "WheelScroll"))
}

pub fn check(root: &Path, allow: &Allow) -> Vec<String> {
    let allowed = |rel: &str| allow.scroll.iter().any(|(p, _)| p == rel);
    let mut bad = Vec::new();
    for f in walk::qml(root) {
        let rel = walk::rel(root, &f);
        let (views, wheels) = counts(&std::fs::read_to_string(&f).unwrap_or_default());
        if views > wheels && !allowed(&rel) {
            bad.push(format!(
                "{rel}: {views} scroll view(s), {wheels} WheelScroll: use StyledFlickable / StyledListView (blocks) or add a WheelScroll (091)"
            ));
        }
    }
    for (p, _) in &allow.scroll {
        match std::fs::read_to_string(root.join(p)) {
            Err(_) => bad.push(format!("{p}: gone; drop its scroll line from {FILE}")),
            Ok(text) => {
                let (views, wheels) = counts(&text);
                if views <= wheels {
                    bad.push(format!(
                        "{p}: needs no exception any more; drop its scroll line from {FILE}"
                    ));
                }
            }
        }
    }
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_whole_objects_only() {
        assert_eq!(counts("ListView {\n WheelScroll { view: x }\n}"), (1, 1));
        assert_eq!(counts("StyledListView {}\nStyledFlickable {"), (0, 0));
        assert_eq!(counts("GridView{ }\nFlickable {\n// ListView {"), (2, 0));
        assert_eq!(
            counts("x: ListView.view.width\nFlickable.StopAtBounds"),
            (0, 0)
        );
        assert_eq!(counts("component Strip: ListView {"), (1, 0));
    }
}
