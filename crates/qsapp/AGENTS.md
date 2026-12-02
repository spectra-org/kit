# crates/qsapp: notes for agents
Read the root AGENTS.md first; this file adds the rules for crates/qsapp. Tier: stable.

## Rules
- `spectra-qsapp` (103), an app window as its own Quickshell process: `<app> app open|toggle|close|quit [--qs] [--shell-dir]` (asks it over `qs ipc`, else starts `qs -p <entry>` detached; picks qs; bakes `SPECTRA_QS_FALLBACK`), one `Spec` per app; used by music, calendar, the vault and the share picker.
- A kit crate (117, no Spectra crate): app names come only in a `Spec`; never name an app here.
- An app of another build (108: started from another entry) is never asked: ours starts and the app's `claim()` has the older one quit.
- Never open, toggle or quit the user's running app windows in checks: use temp XDG_RUNTIME_DIR and a private Xvfb (`-nolisten unix`), never `/tmp/.X11-unix`.

## Gotchas
- qs is picked in this order: `--qs`, `SPECTRA_QS`, the qs of the running app, PATH, the baked `SPECTRA_QS_FALLBACK`, plain `qs`. The bake (`build.rs`) reruns when PATH or SPECTRA_QS_FALLBACK change.
- `qs ipc -p <entry> call <target> <verb>` fails when none runs; that failure is how "not running" is detected.
- Started detached, output to the app's log in its state dir (e.g. `music/app.log`, `calendar/app.log`, `vault/app.log`).
- Quickshell loads only files under the entry's directory (following links), so each app's `shell/` links its kit in.

## Live test
1. `cargo test -p spectra-qsapp`.
2. `nix develop -c spectra-org/music/tools/build-test/run.sh app` (two installs in temp dirs, private bus, Xvfb).
3. Look for: B opened while A runs makes A quit; B again is asked, not restarted.
Details: [shell: docs/running.md](https://github.com/spectra-org/shell/blob/master/docs/running.md) (music, calendar window).
