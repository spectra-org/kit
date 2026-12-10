# QML kit

The QML every Spectra app window shares with the shell (144, 117): the colour roles and the theme file, the minimal design's scale, the building blocks, motion, the app window and the accounts pages, and the fonts. No app logic and no daemon client in it (Look still carries a few per-feature sizes); it is the QML half of the `kit` repo.

## How it works now

- `core/`: `Theme` (colour roles), `ThemeFile` (reads `$XDG_STATE_HOME/spectra/theme.json`, the contract of `crates/theme-file`), `SessionEnv`, `Fonts` (the bundled font files loaded once; Look picks the theme's family from them), `AppScope` (an app started in its own systemd scope under app.slice, so a restart of the shell's service leaves it running; `openUrl` opens a link through xdg-open that way), `Paths`, `ServiceLink` (a service socket with reconnect).
- `designs/minimal/`: `Look` (the one size/spacing/type scale), `AppWindow`, `SelectionRing`, `CalendarMenu`, `blocks/` (Surface, Button, Field, StyledListView, … and the tint shader), `motion/`, `accounts/` (the accounts page, 106; the shared-account choice and share box, 174; Fill from vault, 173).
- `modules/`: `accounts/` (`accounts.js` the words; `SharedAccounts` the shared accounts file; `VaultFill` the vault link for Fill from vault), `windows/` (AppLink, window memory, the key engine).
- `assets/fonts`: an ignored link the dev shell makes (`nix/fonts.nix`).
- Users link it in at the kit's own paths, so its relative imports (`../../../core`) resolve in their tree: `shell/` links every part (its `core/` and `designs/minimal/` keep their own qmldir for their own files); the apps' `shell/` link the parts they use (listed in their `links.txt`). Quickshell resolves imports by the path in the tree, not the link's target.
- Nix: `.#spectra-qml-kit` ([`shell: nix/package.nix`](https://github.com/spectra-org/shell/blob/master/nix/package.nix)) is the kit as files with shaders built and fonts copied; its `linkIn <dir>` turns a tree's links into the kit into copies from the package. The shell's and the apps' packages use it, so none of them reads `qml` or `shell/` from the source.

## Files

- `core/`, `designs/minimal/`, `modules/`: the QML; [`shell: nix/package.nix`](https://github.com/spectra-org/shell/blob/master/nix/package.nix), `nix/fonts.nix`.
