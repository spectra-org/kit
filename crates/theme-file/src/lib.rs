//! theme.json v1: the resolved colours as a file. The daemon writes it; the
//! shared QML kit, the apps and spectra-theming read it. Readers accept
//! every version up to [`VERSION`] (a file without `version`
//! reads as version 0) and ignore keys they don't know.

pub mod base16;
pub mod scheme_yaml;
mod source;

pub use source::{ENV as SOURCE_ENV, ThemeSettings, ThemeSource};

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The version this crate writes and the newest it reads.
pub const VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeFile {
    /// 0: written before versions existed.
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub scheme: String,
    /// `dark` | `light`.
    #[serde(default = "dark")]
    pub mode: String,
    /// Role (047) → `#rrggbb`.
    #[serde(default)]
    pub colours: BTreeMap<String, String>,
    /// `base00`…`base0F` → `#rrggbb`: what base16 templates (Stylix,
    /// tinted-theming) expect.
    #[serde(default)]
    pub base16: BTreeMap<String, String>,
    #[serde(default)]
    pub transition: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    /// The colours of the wallpaper picker's preview, not of a picked
    /// wallpaper: followed by the shell, left alone by other apps (they would
    /// restyle the desktop on every hover).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub preview: bool,
}

fn dark() -> String {
    "dark".into()
}

impl Default for ThemeFile {
    fn default() -> Self {
        ThemeFile {
            version: VERSION,
            scheme: String::new(),
            mode: dark(),
            colours: BTreeMap::new(),
            base16: BTreeMap::new(),
            transition: false,
            style: None,
            font: None,
            preview: false,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// Not JSON or not the shape.
    Invalid(String),
    /// Written by a newer Spectra.
    Newer(u32),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Invalid(e) => write!(f, "theme.json: {e}"),
            Error::Newer(v) => write!(f, "theme.json: version {v} is newer than {VERSION}"),
        }
    }
}

impl std::error::Error for Error {}

impl ThemeFile {
    /// Reads a theme.json; an older file without base16 gets it from its roles.
    pub fn parse(text: &str) -> Result<ThemeFile, Error> {
        let mut t: ThemeFile =
            serde_json::from_str(text).map_err(|e| Error::Invalid(e.to_string()))?;
        if t.version > VERSION {
            return Err(Error::Newer(t.version));
        }
        if !base16::complete(&t.base16) {
            t.base16 = base16::from_roles(&t.colours).unwrap_or_default();
        }
        Ok(t)
    }

    /// The JSON written (always the current version).
    pub fn to_json(&self) -> String {
        let mut t = self.clone();
        t.version = VERSION;
        serde_json::to_string(&t).expect("theme file serialises")
    }
}

#[cfg(test)]
mod tests;
