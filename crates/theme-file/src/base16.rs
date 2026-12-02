//! The base16 view of a scheme. A scheme may bring its own 16 colours (the
//! shipped Catppuccin has base16-schemes' values, the same Stylix uses);
//! otherwise they come from the roles. The role choice reproduces those
//! Catppuccin values from Spectra's Catppuccin roles, so both paths agree.

use std::collections::BTreeMap;

pub const KEYS: [&str; 16] = [
    "base00", "base01", "base02", "base03", "base04", "base05", "base06", "base07", "base08",
    "base09", "base0A", "base0B", "base0C", "base0D", "base0E", "base0F",
];

/// Per key, the roles to try in order.
const FROM: [&[&str]; 16] = [
    &["surface"],
    &["surfaceContainerHigh"],
    &["surfaceContainerHighest"],
    &["outline"],
    &["onSurfaceVariant"],
    &["onSurface"],
    &["onErrorContainer", "onSurface"],
    &["secondary"],
    &["red", "error"],
    &["peach", "tertiary"],
    &["yellow", "tertiary"],
    &["green", "secondary"],
    &["teal", "secondary"],
    &["primary"],
    &["tertiary"],
    &["flamingo", "pink", "error"],
];

pub fn is_hex(v: &str) -> bool {
    v.len() == 7 && v.starts_with('#') && v[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

/// All 16 keys, each `#rrggbb`.
pub fn complete(b: &BTreeMap<String, String>) -> bool {
    KEYS.iter().all(|k| b.get(*k).is_some_and(|v| is_hex(v)))
}

/// The 16 colours from the roles; `None` when a needed role is missing.
pub fn from_roles(colours: &BTreeMap<String, String>) -> Option<BTreeMap<String, String>> {
    KEYS.iter()
        .zip(FROM)
        .map(|(k, roles)| {
            let v = roles.iter().find_map(|r| colours.get(*r))?;
            Some((k.to_string(), v.to_ascii_lowercase()))
        })
        .collect()
}

/// A scheme's own base16 block (any JSON object), when complete.
pub fn from_block(v: &serde_json::Value) -> Option<BTreeMap<String, String>> {
    let m: BTreeMap<String, String> = KEYS
        .iter()
        .filter_map(|k| Some((k.to_string(), v.get(*k)?.as_str()?.to_ascii_lowercase())))
        .collect();
    complete(&m).then_some(m)
}
