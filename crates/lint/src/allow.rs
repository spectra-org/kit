//! `tools/arch-allow.txt`: today's exceptions, a ratchet (an entry that is no
//! longer needed fails too). One per line:
//! - `size <file> <lines>`: may not grow past it;
//! - `hyprland <design file>`: imports Quickshell.Hyprland;
//! - `module-import <module file> <module>`: a module importing another;
//! - `scroll <file> <why…>`: a scroll view that keeps Qt's own wheel;
//! - `window <file> <why…>`: an AppWindow still without WindowControls.

use std::collections::BTreeMap;
use std::path::Path;

pub const FILE: &str = "tools/arch-allow.txt";

#[derive(Default, Debug)]
pub struct Allow {
    pub size: BTreeMap<String, usize>,
    pub hyprland: Vec<String>,
    pub module_import: Vec<(String, String)>,
    pub scroll: Vec<(String, String)>,
    pub window: Vec<(String, String)>,
}

impl Allow {
    /// The repo's list; none is an empty one.
    pub fn read(root: &Path) -> Allow {
        Allow::parse(&std::fs::read_to_string(root.join(FILE)).unwrap_or_default())
    }

    pub fn parse(text: &str) -> Allow {
        let mut a = Allow::default();
        for l in text.lines() {
            let w: Vec<&str> = l.split_whitespace().collect();
            match w.as_slice() {
                [] => {}
                [c, ..] if c.starts_with('#') => {}
                ["size", p, n] => {
                    let n = n.parse().unwrap_or_else(|_| panic!("{FILE}: {l:?}"));
                    a.size.insert(p.to_string(), n);
                }
                ["hyprland", p] => a.hyprland.push(p.to_string()),
                ["module-import", p, m] => a.module_import.push((p.to_string(), m.to_string())),
                ["scroll", p, why @ ..] if !why.is_empty() => {
                    a.scroll.push((p.to_string(), why.join(" ")))
                }
                ["window", p, why @ ..] if !why.is_empty() => {
                    a.window.push((p.to_string(), why.join(" ")))
                }
                _ => panic!("{FILE}: can't read {l:?}"),
            }
        }
        a
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_kind() {
        let a = Allow::parse(
            "# c\n\nsize a.qml 510\nhyprland d/X.qml\nmodule-import m/a/A.qml ../b\nscroll s.qml it snaps\n",
        );
        assert_eq!(a.size["a.qml"], 510);
        assert_eq!(a.hyprland, ["d/X.qml"]);
        assert_eq!(a.module_import, [("m/a/A.qml".into(), "../b".into())]);
        assert_eq!(a.scroll, [("s.qml".into(), "it snaps".into())]);
        assert!(a.window.is_empty());
        let a = Allow::parse("window w.qml not yet\n");
        assert_eq!(a.window, [("w.qml".into(), "not yet".into())]);
    }

    #[test]
    #[should_panic]
    fn a_scroll_entry_needs_a_reason() {
        Allow::parse("scroll s.qml\n");
    }
}
