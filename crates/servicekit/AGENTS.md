# crates/servicekit: notes for agents
Read the root AGENTS.md first; this file adds the rules for crates/servicekit. Tier: stable.

## Rules
- `spectra-servicekit` (112), what the app services share: an `App` (names) gives paths, launch/start (spawn or systemd), config source + load (`AppConfig`), the config `Watch`, atomic writes; feature `runtime` (default; the apps' core crates use `default-features = false`): the one-service-per-socket `claim`, the shutdown signal, the CLI's JSON-line `Link`. Each app's core keeps thin wrappers (`paths`, `launch`, `config::file`).
- A kit crate (117): no Spectra feature or app name in it; an app's names come only through its `App`. Depends on `spectra-build` (and `spectra-rt` with `runtime`).
- Core crates and the daemon's clients use `default-features = false` (no runtime); keep the runtime parts behind the feature.
- `SPECTRA_SERVICES=systemd` (set by home-manager `programs.spectra.advanced.services.manage`) makes every start `systemctl --user start spectra-<app>.service`; a missing unit falls back to spawning. [`shell: tools/dev`](https://github.com/spectra-org/shell/blob/master/tools/dev) sets `SPECTRA_SERVICES=spawn`.
- Never start or claim a service on the user's real sockets in checks: a temp SPECTRA_SOCKET puts every service socket beside it (`<SPECTRA_SOCKET>-<app>`).

## Gotchas
- Binary lookup: `SPECTRA_<APP>` first, else beside the caller's own binary, else PATH.
- `installed::on`: a config that sets `enable` decides; without it the app is on where its service binary is installed, with or without an account.
- Config source: the app's own file (and its env override, e.g. SPECTRA_MUSIC_CONFIG) wins over the `[app]` table of config.toml.
- `backoff` is the clients' restart pacing; `started_within` drives their faster polling after a start.

## Live test
1. `cargo test -p spectra-servicekit`.
2. `cargo test -p spectra-music -p spectra-calendar -p spectra-home` (claims, config load and watch).
3. A temp `SPECTRA_SOCKET`: a second `<app> serve` on it does not take the socket (claim: a file lock beside it); with `SPECTRA_SERVICES=systemd` and no unit, the start falls back to spawning.
Details: [shell: docs/running.md](https://github.com/spectra-org/shell/blob/master/docs/running.md) (music, calendar, home).
