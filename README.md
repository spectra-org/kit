# Spectra kit

The code the [Spectra shell](https://github.com/spectra-org/shell) and its apps share. You only need it if you work on Spectra itself.

## What's in it

- `spectra-rt`: a small async runtime over smol, with a test macro.
- `spectra-secret` and `spectra-accounts`: keyring, password files, accounts, Nextcloud sign-in.
- `spectra-servicekit` and `spectra-qsapp`: a service's socket and paths, starting a Quickshell window.
- `spectra-dav` and `spectra-portal`: WebDAV for CalDAV/CardDAV, the XDG file chooser.
- `spectra-theme-file` (`theme.json`), `spectra-build`, and `spectra-lint` (the checks every repo runs).
- `nix/modules/`: what every app's Home Manager module is built from.
- The QML kit (`qml/`): colours, sizes, building blocks and the app window.

Each crate's README says how it works. Code goes in only when a second repo needs it.

## Use

```toml
spectra-rt = { git = "https://github.com/spectra-org/kit", tag = "v0.3.0" }
```

In Nix: `inputs.kit.url = "github:spectra-org/kit/v0.3.0";` and `inputs.kit.packages.${system}.spectra-qml-kit`. `tools/workspace link` points every repo at local checkouts instead.

## Development

```sh
nix develop -c cargo test --workspace
nix flake check
```

## License

GPL-3.0-only. Code adapted from Caelestia is listed in `CREDITS.md`.
