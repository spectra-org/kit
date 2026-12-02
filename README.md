# Spectra kit

What [Spectra](https://github.com/spectra-org/shell)'s shell and its apps ([music](https://github.com/spectra-org/music), [calendar](https://github.com/spectra-org/calendar), [home](https://github.com/spectra-org/home), [theming](https://github.com/spectra-org/theming), [vault](https://github.com/spectra-org/vault)) share: no feature and no app logic in it.

- **Rust kits** (`crates/`): `spectra-rt` (the async runtime facade over smol), `spectra-macros`, `spectra-secret` (keyring and secret files), `spectra-accounts`, `spectra-qsapp` (starting a Quickshell app), `spectra-build`, `spectra-servicekit` (a service's socket protocol), `spectra-theme-file` (theme.json). Each crate's README says how it works now.
- **QML kit** (`qml/`, package `.#spectra-qml-kit`): the colour roles and the theme file, the minimal design's size scale, the building blocks, motion, the app window, the accounts pages and the fonts.
- **Nix module helpers** (`nix/modules/`): what every app's home-manager module is built from.

## Use
Cargo (one tag for the whole kit):
```toml
spectra-rt = { git = "https://github.com/spectra-org/kit", tag = "v0.3.0" }
```
Nix: `inputs.kit.url = "git+https://github.com/spectra-org/kit?ref=refs/tags/v0.3.0";`, then `inputs.kit.packages.${system}.spectra-qml-kit`.

## Licence
GPL-3.0-only (`LICENSE`). Code adapted from Caelestia: `CREDITS.md`.
