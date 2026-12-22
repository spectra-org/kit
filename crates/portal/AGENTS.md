# crates/portal: notes for agents
Read the root AGENTS.md first; this file adds the rules for crates/portal. Tier: stable.

## Rules
- `spectra-portal` (188): the XDG portal's file chooser client the apps share. A kit crate (117): no app or feature in it; an option only one app asks for goes in only when a second app could use it.
- Tests and checks never reach the session bus or the real portal (it would open a real dialog on the user's desktop): the `fake` portal on `fake::private_bus()`, or the sandbox's private bus.
- Never log a picked URI or path (they name the user's files).

## Gotchas
- The answer is the Request's `Response` signal, not the reply: the match rule is added before the call. The fake sends `Response` before replying, as xdg-desktop-portal does, so a late listener loses it (the test would hang).
- `Error` is told apart by the D-Bus error's name inside zbus's message (`ServiceUnknown`, `UnknownMethod`, …): zbus wraps it differently per call path.

## Live test
1. `cargo test -p spectra-portal --all-features` (needs `dbus-daemon` on PATH: the dev shell has one; skipped without).
2. In each dependent (connect, mail): its tests with this checkout patched in (a git-ignored `.cargo/config.toml`), then the app's own chooser check inside `tools/sandbox`.
