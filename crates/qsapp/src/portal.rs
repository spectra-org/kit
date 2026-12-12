//! `<app> app colours` (179): the desktop's light/dark preference and accent
//! colour from the XDG portal (`org.freedesktop.portal.Settings`,
//! namespace `org.freedesktop.appearance`), one JSON line now and one per
//! change: `{"dark":true|false|null,"accent":"#rrggbb"|null}` (null: the
//! desktop says nothing). The QML kit's Theme runs it while an app has no
//! Spectra theme; Quickshell has no D-Bus of its own. Ends when the bus or
//! the reader goes away.

use std::io::Write;

use spectra_rt::stream::StreamExt;
use zbus::{Connection, Proxy, Variant};

const DEST: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";
const IFACE: &str = "org.freedesktop.portal.Settings";
const NS: &str = "org.freedesktop.appearance";

/// What the desktop said so far.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Appearance {
    pub dark: Option<bool>,
    pub accent: Option<[u8; 3]>,
}

impl Appearance {
    /// Takes one setting of the appearance namespace; false when `key` is
    /// not one of ours.
    pub fn set(&mut self, key: &str, v: &Variant<'_>) -> bool {
        match key {
            "color-scheme" => self.dark = scheme(v),
            "accent-color" => self.accent = accent(v),
            _ => return false,
        }
        true
    }

    /// The line for the QML kit.
    pub fn line(&self) -> String {
        serde_json::json!({
            "dark": self.dark,
            "accent": self.accent.map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}")),
        })
        .to_string()
    }
}

/// `Read` wraps the value in one more variant than `ReadOne`.
fn inner<'a, 'v>(v: &'a Variant<'v>) -> &'a Variant<'v> {
    match v {
        Variant::Variant(b) => inner(b),
        v => v,
    }
}

/// `color-scheme`: 0 no preference, 1 dark, 2 light.
fn scheme(v: &Variant<'_>) -> Option<bool> {
    match inner(v) {
        Variant::U32(1) => Some(true),
        Variant::U32(2) => Some(false),
        _ => None,
    }
}

/// `accent-color`: (ddd) sRGB in 0..1; anything outside means unset.
fn accent(v: &Variant<'_>) -> Option<[u8; 3]> {
    let Variant::Structure(s) = inner(v) else {
        return None;
    };
    let mut out = [0u8; 3];
    let fields = s.fields();
    if fields.len() != 3 {
        return None;
    }
    for (o, f) in out.iter_mut().zip(fields) {
        match f {
            Variant::F64(x) if (0.0..=1.0).contains(x) => *o = (x * 255.0).round() as u8,
            _ => return None,
        }
    }
    Some(out)
}

/// One setting: `ReadOne` (portal v2), else `Read`; None when unknown.
async fn read(p: &Proxy<'_>, key: &str) -> Option<zbus::OwnedVariant> {
    if let Ok(v) = p.call("ReadOne", &(NS, key)).await {
        return Some(v);
    }
    p.call("Read", &(NS, key)).await.ok()
}

/// Writes the current line to `out`, then one per change. Returns when the
/// connection closes or `out` fails (the reader quit).
pub async fn watch(c: &Connection, out: &mut impl Write) -> anyhow::Result<()> {
    let p = Proxy::new(c, DEST, PATH, IFACE).await?;
    // Subscribed before the reads, so no change falls between them.
    let mut changes = p.receive_signal("SettingChanged").await?;
    let mut now = Appearance::default();
    for key in ["color-scheme", "accent-color"] {
        if let Some(v) = read(&p, key).await {
            now.set(key, &v);
        }
    }
    writeln!(out, "{}", now.line())?;
    out.flush()?;
    while let Some(m) = changes.next().await {
        let Ok((ns, key, v)) = m
            .body()
            .deserialize::<(String, String, zbus::OwnedVariant)>()
        else {
            continue;
        };
        let before = now;
        if ns == NS && now.set(&key, &v) && now != before {
            writeln!(out, "{}", now.line())?;
            out.flush()?;
        }
    }
    Ok(())
}

/// `<app> app colours`: [`watch`] on the session bus to stdout.
pub fn colours() -> anyhow::Result<()> {
    spectra_rt::block_on(async {
        let c = Connection::session().await?;
        watch(&c, &mut std::io::stdout().lock()).await
    })
}

#[cfg(test)]
#[path = "portal_tests.rs"]
mod tests;
