# qml: notes for agents
Read the root AGENTS.md and [shell: shell/AGENTS.md](https://github.com/spectra-org/shell/blob/master/shell/AGENTS.md) first; this file adds the rules for the QML kit. Tier: stable.

## Rules
- A kit (117, 144): no feature or app logic, no `Daemon` in it (Look's per-feature sizes are the known exception, to move out); nothing here imports outside `qml`, and nothing links out of it.
- Users link it in at the kit's own path (`<tree>/designs/minimal/blocks` → `qml/designs/minimal/blocks`), never a copy. Apps link only into the kit's `qml/`, never into the shell's QML (their `links.txt`); a new link is added on purpose.
- Something an app needs from the shell moves here first (with its imports), then gets linked in.
- The shell's rules hold here too: Look's scale, Theme roles only, scroll views with WheelScroll, files under 300 lines.
- A changed kit file changes the shell and every app window: render the gallery pages of each (Blocks, MusicApp, CalendarWindowPage, PasswordsPage, HomeAccounts).

## Gotchas
- `core/qmldir` and `designs/minimal/qmldir` list the kit's types only; the shell's own `core/qmldir` and `designs/minimal/qmldir` list them again beside the shell's, and so does each app's `designs/minimal/qmldir`. A new kit type goes in all of them.
- The shell links `core/` file by file: a new core file (`DesktopColours.qml`, `desktop-colours.js`) needs a line in the shell's `links.txt` and its `core/qmldir` at the next kit bump; the apps link `core/` whole.
- `assets/fonts` is an ignored link from the dev shell; never commit it.
- The packages never copy `qml` from the source: they take `.#spectra-qml-kit` through `linkIn`.
- **App icons:** an app ships ONE icon template (an SVG with slots `{{icon-tile}}`, `rim`, `muted`, `ink`, `accent`, `warm`) and installs it with `${spectra-qml-kit.installIcon} <template> <name> $out` (`nix/icon.nix`): the template for theming (`share/icons/spectra-templates`: under `share/icons` because NixOS user profiles link only `environment.pathsToLink`, and a folder without `index.theme` is no icon theme, so lookups skip it) and the packaged icon in the default colours, the only copy of that slot→colour table. theming finds the template on its own (shell decision 187); never copy an icon into theming.

## Live test
1. `cargo test -p spectra --test all architecture qmldir scroll_views size_imports`.
2. `nix develop -c spectra-org/shell/tools/gallery/render.sh <out> filled Blocks,MusicApp,CalendarWindowPage,PasswordsPage` (`GALLERY_SCALE=2`); look, then delete `<out>`.
3. `nix build .#checks.x86_64-linux.shell-load .#spectra-music .#spectra-calendar .#spectra-vault`.
Details: [shell: shell/AGENTS.md](https://github.com/spectra-org/shell/blob/master/shell/AGENTS.md).
