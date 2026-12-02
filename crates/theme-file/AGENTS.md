# crates/theme-file: notes for agents
Read the root AGENTS.md first; this file adds the rules for crates/theme-file. Tier: stable.

## Rules
- `spectra-theme-file` (116), theme.json v1 (`version`, roles, `base16`), the contract between the daemon (its one writer) and every reader. A kit crate (117): serde only, no Spectra feature or app name in it.
- The daemon ([`shell: crates/theme`](https://github.com/spectra-org/shell/blob/master/crates/theme)) is the only writer of `$XDG_STATE_HOME/spectra/theme.json`; apps only read it.
- Compatibility: readers take every version up to `VERSION` and ignore unknown keys. Adding a key is fine; renaming or changing the meaning of one needs a new `VERSION` and a decision. Keep `parse` filling what older files lack (e.g. `base16` from the roles).
- A change here also touches the QML reader `qml/core/ThemeFile.qml` (the shell and every app window repaint from it): keep both in step.

## Gotchas
- `preview` is true while the colours are the wallpaper picker's preview: the shell follows it at once, [theming](https://github.com/spectra-org/theming) only after `preview_delay_ms`, other apps not at all.
- `to_json` always writes the current version, whatever was parsed.
- Colours are `#rrggbb` only (`base16::is_hex`); `complete` checks all of base00…base0F.
- Live checks write the file only under a temp XDG_STATE_HOME: the user's shell and theming service watch the real one and repaint everything.

## Live test
1. `cargo test -p spectra-theme-file`.
2. `cargo test -p spectra-theme -p spectra-theming`.
3. A temp daemon with a temp XDG_STATE_HOME (and the rest of the live-check config): read `spectra/theme.json` there.
Details: [shell: docs/running.md](https://github.com/spectra-org/shell/blob/master/docs/running.md) (look, wallpaper colours, live theming).
