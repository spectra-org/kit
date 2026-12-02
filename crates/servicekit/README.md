# spectra-servicekit

What the app services share (112). An app describes itself once as an `App` (its names); its core crate keeps thin wrappers (`paths`, `launch`, `config::file`) with its own names.

## How it works now

- `paths`: socket, state and config paths (a service socket sits beside `SPECTRA_SOCKET` as `<SPECTRA_SOCKET>-<app>`, else `$XDG_RUNTIME_DIR/spectra-<app>.sock`); `env`: the environment as a lookup (a map in tests)
- `launch`: the service binary (`SPECTRA_<APP>`, else beside ours, else PATH), start by spawn or systemd (`SPECTRA_SERVICES=systemd`: `systemctl --user start spectra-<app>.service`; a failing or missing unit falls back to spawning)
- `installed`: an app is on where it is installed unless its config sets `enable`
- `config`: the source (own file, else the `[app]` table of config.toml) and the load (`AppConfig`); `watch`: the config watch
- `fsutil`: atomic writes; `backoff`: when a client starts the service again; `wire`: one message as a JSON line; `prompt`: a CLI question on the terminal (secrets without echo)
- Feature `runtime` (default): `socket` (the one-service-per-socket `claim`), `signal` (shutdown), `link` (the CLI's JSON-line connection). The apps' core crates use `default-features = false`
- Used by the music, calendar, home, vault and theming apps, the browser host and the daemon's app clients (music, calendar, home, vault).
- History: decisions 112 (the service kit, phase 2 of the 079 refactor), 107 (`SPECTRA_SERVICES`, the user units), 117 (a kit crate) ([shell: docs/decisions](https://github.com/spectra-org/shell/blob/master/docs/decisions)).

A kit crate (117): no Spectra feature or app name in it; depends on `spectra-build` (and `spectra-rt` with `runtime`).

## Files

- `src/app.rs` (`App`), `src/paths.rs`, `src/env.rs`, `src/launch.rs`, `src/installed.rs`, `src/config.rs`, `src/watch.rs`, `src/fsutil.rs`, `src/backoff.rs`, `src/wire.rs`, `src/prompt.rs`.
- With `runtime`: `src/socket.rs` (`claim`), `src/signal.rs`, `src/link.rs`.
