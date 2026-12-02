//! A base16 scheme YAML (the file Stylix is seeded with) as Spectra roles,
//! so one file feeds both. Reads the tinted-theming format (`palette:`,
//! `variant:`) and the older flat one (`scheme:`, hex without `#`). Only
//! the flat `key: value` lines base16 files use are read; no YAML library.

use std::collections::BTreeMap;

use crate::base16;

/// Spectra's colour roles (047); the theme crate checks this against its list.
pub const ROLES: [&str; 28] = [
    "primary",
    "onPrimary",
    "primaryContainer",
    "onPrimaryContainer",
    "secondary",
    "onSecondary",
    "secondaryContainer",
    "onSecondaryContainer",
    "tertiary",
    "onTertiary",
    "tertiaryContainer",
    "onTertiaryContainer",
    "surface",
    "surfaceContainerLowest",
    "surfaceContainerLow",
    "surfaceContainer",
    "surfaceContainerHigh",
    "surfaceContainerHighest",
    "onSurface",
    "onSurfaceVariant",
    "outline",
    "outlineVariant",
    "error",
    "onError",
    "errorContainer",
    "onErrorContainer",
    "shadow",
    "scrim",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Base16Scheme {
    pub name: Option<String>,
    /// From `variant`; without it, from base00's brightness.
    pub dark: bool,
    /// `base00`…`base0F` → `#rrggbb`, lower-case.
    pub base16: BTreeMap<String, String>,
}

/// The value of a `key: value` line: quoted, or up to a ` #` comment.
fn value(rest: &str) -> &str {
    let rest = rest.trim();
    for q in ['"', '\''] {
        if let Some(inner) = rest.strip_prefix(q) {
            return inner.split(q).next().unwrap_or("");
        }
    }
    rest.split(" #").next().unwrap_or("").trim()
}

fn hex(v: &str) -> Option<String> {
    let h = format!("#{}", v.strip_prefix('#').unwrap_or(v)).to_ascii_lowercase();
    base16::is_hex(&h).then_some(h)
}

fn channels(h: &str) -> [f64; 3] {
    [1, 3, 5].map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f64)
}

/// `a` moved `t` of the way to `b`.
fn mix(a: &str, b: &str, t: f64) -> String {
    let (a, b) = (channels(a), channels(b));
    let c: Vec<String> = (0..3)
        .map(|i| format!("{:02x}", (a[i] + (b[i] - a[i]) * t).round() as u8))
        .collect();
    format!("#{}", c.concat())
}

fn is_dark(h: &str) -> bool {
    let [r, g, b] = channels(h);
    0.2126 * r + 0.7152 * g + 0.0722 * b < 128.0
}

pub fn parse(text: &str) -> Result<Base16Scheme, String> {
    let mut name = None;
    let mut variant = None;
    let mut raw = BTreeMap::new();
    for line in text.lines() {
        let Some((key, rest)) = line.split_once(':') else {
            continue;
        };
        let (key, v) = (key.trim(), value(rest));
        match key {
            "name" | "scheme" if !v.is_empty() => name = Some(v.to_string()),
            "variant" => variant = Some(v.to_ascii_lowercase()),
            k if base16::KEYS.contains(&k) => {
                raw.insert(k.to_string(), v.to_string());
            }
            _ => {}
        }
    }
    let mut out = BTreeMap::new();
    for k in base16::KEYS {
        let v = raw.get(k).ok_or_else(|| format!("missing {k}"))?;
        let h = hex(v).ok_or_else(|| format!("{k}: {v:?} is not a hex colour"))?;
        out.insert(k.to_string(), h);
    }
    let dark = match variant.as_deref() {
        Some("light") => false,
        Some("dark") => true,
        _ => is_dark(&out["base00"]),
    };
    Ok(Base16Scheme {
        name,
        dark,
        base16: out,
    })
}

/// The roles (and the palette roles) from a complete base16 block: the
/// inverse of `base16::from_roles`, plus the surfaces and on-colours base16
/// has no slot for (pushed towards black when dark, white when light).
pub fn roles(b: &BTreeMap<String, String>, dark: bool) -> BTreeMap<String, String> {
    let g = |k: &str| b[k].clone();
    let far = if dark { "#000000" } else { "#ffffff" };
    let lowest = mix(&b["base00"], far, 0.35);
    let container = |k: &str| mix(&b["base00"], &b[k], 0.3);
    let on_surface = g("base05");
    let pairs = [
        ("primary", g("base0D")),
        ("onPrimary", lowest.clone()),
        ("primaryContainer", container("base0D")),
        ("onPrimaryContainer", on_surface.clone()),
        ("secondary", g("base07")),
        ("onSecondary", lowest.clone()),
        ("secondaryContainer", container("base07")),
        ("onSecondaryContainer", on_surface.clone()),
        ("tertiary", g("base0E")),
        ("onTertiary", lowest.clone()),
        ("tertiaryContainer", container("base0E")),
        ("onTertiaryContainer", on_surface.clone()),
        ("surface", g("base00")),
        ("surfaceContainerLowest", lowest.clone()),
        ("surfaceContainerLow", lowest.clone()),
        ("surfaceContainer", mix(&b["base00"], far, 0.17)),
        ("surfaceContainerHigh", g("base01")),
        ("surfaceContainerHighest", g("base02")),
        ("onSurface", on_surface),
        ("onSurfaceVariant", g("base04")),
        ("outline", g("base03")),
        ("outlineVariant", g("base02")),
        ("error", g("base08")),
        ("onError", lowest),
        ("errorContainer", container("base08")),
        ("onErrorContainer", g("base06")),
        ("shadow", "#000000".into()),
        ("scrim", "#000000".into()),
        ("red", g("base08")),
        ("peach", g("base09")),
        ("yellow", g("base0A")),
        ("green", g("base0B")),
        ("teal", g("base0C")),
        ("sky", g("base0C")),
        ("blue", g("base0D")),
        ("mauve", g("base0E")),
        ("pink", g("base0F")),
    ];
    pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

#[cfg(test)]
#[path = "scheme_yaml_tests.rs"]
mod tests;
