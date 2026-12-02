//! QML import layers: a design file never imports `Quickshell.Hyprland` (016;
//! a module does), and a module never imports another module (shared ones
//! aside). Exceptions: `hyprland` and `module-import` lines in arch-allow.txt.

use std::path::Path;

use crate::allow::{Allow, FILE};
use crate::size::sources;

/// QML modules every module may use (a kit or a platform wrapper).
const SHARED_MODULES: &[&str] = &["accounts", "windows", "audio"];

fn imports(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim)
        .filter_map(|l| l.strip_prefix("import "))
}

/// The other module `target` names from a file of module `m` at `r`, if any.
fn other_module<'a>(r: &str, m: &str, target: &'a str) -> Option<&'a str> {
    // "../<other>" from the module's root, "../../modules/<other>" from deeper.
    let other = target
        .strip_prefix("../")
        .filter(|t| !t.starts_with('.'))
        .map(|t| t.split('/').next().unwrap_or(t))
        .filter(|t| *t != m && !t.ends_with(".js") && !SHARED_MODULES.contains(t))?;
    let depth_ok = r
        .split_once("/modules/")
        .map(|(_, rest)| rest.matches('/').count())
        == Some(1);
    depth_ok.then_some(other)
}

pub fn check(root: &Path, allow: &Allow) -> Vec<String> {
    let mut hypr = Vec::new();
    let mut cross = Vec::new();
    for (r, p) in sources(root) {
        if !r.ends_with(".qml") && !r.ends_with(".js") {
            continue;
        }
        let text = std::fs::read_to_string(&p).unwrap_or_default();
        let in_design = r.contains("/designs/") || r.starts_with("designs/");
        let module = r
            .split_once("/modules/")
            .and_then(|(_, rest)| rest.split('/').next())
            .filter(|_| !in_design);
        for i in imports(&text) {
            if in_design && i.starts_with("Quickshell.Hyprland") {
                hypr.push(r.clone());
            }
            if let Some(m) = module {
                let target = i.split_whitespace().next().unwrap_or("").trim_matches('"');
                if let Some(o) = other_module(&r, m, target) {
                    cross.push((r.clone(), format!("../{o}")));
                }
            }
        }
    }
    let mut bad = Vec::new();
    for h in &hypr {
        if !allow.hyprland.contains(h) {
            bad.push(format!(
                "{h}: imports Quickshell.Hyprland in a design (use a module)"
            ));
        }
    }
    for h in &allow.hyprland {
        if !hypr.contains(h) {
            bad.push(format!(
                "{h}: no longer imports Quickshell.Hyprland; remove it from {FILE}"
            ));
        }
    }
    for c in &cross {
        if !allow.module_import.contains(c) {
            bad.push(format!(
                "{}: imports module {} (a module never imports another)",
                c.0, c.1
            ));
        }
    }
    for c in &allow.module_import {
        if !cross.contains(c) {
            bad.push(format!("{} {}: gone; remove it from {FILE}", c.0, c.1));
        }
    }
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_module_naming_another_is_found_at_its_root_only() {
        let r = "shell/modules/dock/Dock.qml";
        assert_eq!(other_module(r, "dock", "../media"), Some("media"));
        assert_eq!(other_module(r, "dock", "../accounts"), None);
        assert_eq!(other_module(r, "dock", "../dock"), None);
        assert_eq!(other_module(r, "dock", "../x.js"), None);
        assert_eq!(
            other_module("shell/modules/dock/a/A.qml", "dock", "../b"),
            None
        );
    }
}
