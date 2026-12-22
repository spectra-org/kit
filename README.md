# Spectra kit

The code that the [Spectra shell](https://github.com/spectra-org/shell) and its apps ([music](https://github.com/spectra-org/music), [calendar](https://github.com/spectra-org/calendar), [home](https://github.com/spectra-org/home), [theming](https://github.com/spectra-org/theming), [vault](https://github.com/spectra-org/vault)) share. It holds no feature and no app logic; code goes in only when a second repo needs it. You only need this repo if you work on Spectra itself.

What is in it:

| Part | Where |
| --- | --- |
| `spectra-rt`, an async runtime facade over smol, and its test macro (`spectra-macros`) | `crates/rt`, `crates/macros` |
| `spectra-secret` (keyring, password files and commands) and `spectra-accounts` (accounts kept in an app's state, the shared accounts file, Nextcloud Login Flow v2) | `crates/secret`, `crates/accounts` |
| `spectra-servicekit` (a service's socket, paths and launch), `spectra-qsapp` (starting a Quickshell app window) | `crates/servicekit`, `crates/qsapp` |
| `spectra-dav` (WebDAV for CalDAV and CardDAV apps: transport, discovery, writes with ETags, a fake server for tests) | `crates/dav` |
| `spectra-portal` (the XDG portal's file chooser: open, folder, save; a fake portal for tests) | `crates/portal` |
| `spectra-theme-file` (`theme.json`), `spectra-build` (which build of a service runs), `spectra-lint` (the tree checks every repo runs) | `crates/theme-file`, `crates/build`, `crates/lint` |
| The QML kit: colour roles, the size scale, building blocks, motion, the app window, the accounts pages, fonts | `qml/`, package `spectra-qml-kit` |
| What every app's Home Manager module is built from | `nix/modules/` |

Each crate's own README says how it works.

## Use

The whole kit has one version. In Cargo:

```toml
spectra-rt = { git = "https://github.com/spectra-org/kit", tag = "v0.3.0" }
```

In Nix: `inputs.kit.url = "github:spectra-org/kit/v0.3.0";`, then `inputs.kit.packages.${system}.spectra-qml-kit`. The apps link the QML kit into their own `shell/` folders (`links.txt`); `tools/workspace link` points every repo at local checkouts instead of the tags.

User docs for Spectra: https://spectra-org.github.io.

## Licence

GPL-3.0-only (`LICENSE`). Code adapted from Caelestia is listed in `CREDITS.md`.
