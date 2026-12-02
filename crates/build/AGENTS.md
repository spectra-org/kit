# crates/build: notes for agents
Read the root AGENTS.md first; this file adds the rules for crates/build. Tier: stable.

## Rules
- `spectra-build` (108), which build a binary is: `Build` (real executable through Nix wrappers + inode/ctime), `compare` (another install / rebuilt / unknown), `Once` (ask once per mismatch). Services send it in `hello` (`exe`, `build`); the daemon's clients replace another install (music: hand-over; calendar, home: quit + start).
- A kit crate (117): std only; no Spectra feature or app name in it.
- `Diff::Unknown` (one side could not tell: a service without `exe`/`build`, a binary that is not there) is never replaced; keep it so.
- Updates (108): a `home-manager switch` takes effect without a manual quit: changed calendar/home units restart, the music unit reloads (`spectra-music handover`: the new build takes over and plays on, `MAINPID` via `NotifyAccess=all`, sent only once the user manager adopted the new service, or systemd SIGKILLs it on a stop; one take-over at a time, a stale one exits; 108 addendum; calendar, home and vault units restart once), the restarted daemon replaces any service of another install (another store path, the dev checkout), and an app window of another build quits when the new one is opened (`<app> app open`, the shell's spectra:music/spectra:calendar).
- Never test against the user's running services or windows: only the isolated tools below.

## Gotchas
- Nix wrappers: `bin/x` execs `bin/.x-wrapped`; `real_exe` resolves that, so two store paths of the same version still differ.
- `Diff::Rebuilt` (same path, new file) is the caller's choice: music replaces only with `[music] player_handover = "build"`, calendar and home always.
- `Once` keys on the pid: a replacement that still differs is left alone (no loop).
- `SPECTRA_BUILD_PROBE` is internal to `src/tests.rs` (a test re-runs its own binary as the probe), not a user setting.

## Live test
1. `cargo test -p spectra-build`.
2. `nix develop -c spectra-org/music/tools/build-test/run.sh [service|app]` (two installs in temp dirs, private bus and Xvfb).
3. A switch while music plays: `nix build .#checks.x86_64-linux.vm-music-switch` (NixOS VM, part of `nix flake check`).
Details: [shell: docs/running.md](https://github.com/spectra-org/shell/blob/master/docs/running.md) (music; the Updates paragraph of the root AGENTS.md).
