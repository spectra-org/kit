//! `[theme] source` of an app's config (179): where its colours come from.
//! The app hands it to its window as [`ENV`]; the QML kit's Theme reads it.

use serde::Deserialize;

/// The variable the QML kit's Theme reads (`auto` when unset or unknown).
pub const ENV: &str = "SPECTRA_THEME_SOURCE";

/// Where an app window's colours come from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ThemeSource {
    /// Spectra's theme.json, else the desktop's colours (KDE's colour
    /// scheme; elsewhere the portal's light/dark and accent colour), else
    /// the built-in scheme.
    #[default]
    Auto,
    /// Spectra's theme.json, else the built-in scheme; never the desktop's.
    Spectra,
    /// The desktop's colours even while Spectra runs, else the built-in
    /// scheme.
    Desktop,
    /// Always the built-in scheme (Catppuccin Macchiato).
    Builtin,
}

impl ThemeSource {
    /// The value for [`ENV`].
    pub fn as_str(self) -> &'static str {
        match self {
            ThemeSource::Auto => "auto",
            ThemeSource::Spectra => "spectra",
            ThemeSource::Desktop => "desktop",
            ThemeSource::Builtin => "builtin",
        }
    }
}

/// `[theme]`'s `source` key, for an app config that has no `[theme]` of its
/// own yet (one that has adds a `source: ThemeSource` field instead).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ThemeSettings {
    /// `auto` (default) | `spectra` | `desktop` | `builtin`: Spectra's
    /// theme.json, the desktop's colours or the built-in scheme; `auto` takes
    /// the first that is there in that order.
    pub source: ThemeSource,
}
