# spectra-theme-file

theme.json v1 (116): the resolved colours as a file, the contract between the daemon (its one writer, `$XDG_STATE_HOME/spectra/theme.json`) and everything that follows Spectra's colours. Readers take every version up to `VERSION` and ignore keys they don't know.

## How it works now

- `ThemeFile`: `version`, `scheme`, `mode`, `colours` (role → `#rrggbb`, 047), `base16` (`base00`…`base0F`), `transition`, `style`, `font`, `preview` (the picker's preview: the shell follows it, other apps don't)
- `ThemeFile::parse` (an older file gets `base16` from its roles; `Error::Newer` for a newer Spectra), `to_json` (always the current version)
- `ThemeSource` / `ThemeSettings` (179): an app's `[theme] source = "auto" | "spectra" | "desktop" | "builtin"` (JsonSchema docs for the apps' options), handed to its window as `SOURCE_ENV` (`SPECTRA_THEME_SOURCE`, read by the QML kit's Theme)
- `base16`: `KEYS`, `from_roles`, `from_block`, `complete`, `is_hex`
- Data flow: [`shell: crates/theme`](https://github.com/spectra-org/shell/blob/master/crates/theme) (scheme, look, wallpaper colours) resolves the theme → writes the file through this crate → readers: [`theming: /`](https://github.com/spectra-org/theming) (renders other apps' colours), the shared QML kit (`qml/core/ThemeFile.qml` → Theme, Look) in the shell and every app window, the browser extension's icon (through theming).
- Used by `spectra-theme` (the writer), [`theming: /`](https://github.com/spectra-org/theming) (theming-core, theming-service). The shared QML kit reads the same file (`qml/core/ThemeFile.qml`).
- History: decisions 083 (one theme file for every app), 116 (v1 with `version`, `base16`, `preview`, as a kit crate) ([shell: docs/decisions](https://github.com/spectra-org/shell/blob/master/docs/decisions)).

A kit crate (117): serde and schemars only, no Spectra feature or app name in it.

## Files

- `src/lib.rs`: `ThemeFile`, `VERSION`, `parse`, `to_json`, `Error`; `src/base16.rs`; `src/tests.rs`.
- Readers outside Rust: `qml/core/ThemeFile.qml`.
