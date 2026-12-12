# spectra-qsapp

An app window as its own Quickshell process (103): `<app> app open|toggle|close|quit [--qs] [--shell-dir]`.

## How it works now

- `Spec`: one per app (names, entry, env var for the service binary)
- `command(spec, args, log)`: asks a running window over `qs ipc`, else starts `qs -p <entry>` detached; picks qs; bakes `SPECTRA_QS_FALLBACK`
- Which qs (`qs.rs`): `--qs`, else `SPECTRA_QS` (the package's wrapper), else the qs of the running app (a `qs ipc` call wants the same Quickshell), else qs on PATH, else the path baked in at build time (`SPECTRA_QS_FALLBACK`, `build.rs`), else plain `qs`.
- The app gets the service binary in an env var, so it can start the service when none answers, and in `SPECTRA_APP_BIN` (`APP_BIN_ENV`) for the QML kit.
- `app colours` (`portal.rs`, 179): the portal's `org.freedesktop.appearance` `color-scheme` and `accent-color` (`ReadOne`, else `Read`; then `SettingChanged`) as JSON lines `{"dark":…,"accent":"#rrggbb"}`, for the QML kit's Theme when there is no Spectra theme. Tested against a fake portal on a private bus. The app itself keeps one instance (an older one is raised, the new one quits).
- A window of another build (108: started from another entry) is never asked: ours starts and the app's `claim()` has the older one quit
- Used by the music, calendar and vault apps and the share picker ([`shell: crates/share-picker`](https://github.com/spectra-org/shell/blob/master/crates/share-picker)).
- History: decisions 082 (the music window's own process), 103 (the calendar window; the kit), 108 (another build quits) ([shell: docs/decisions](https://github.com/spectra-org/shell/blob/master/docs/decisions)).

A kit crate (117): the app names come in a `Spec`; nothing else of an app in it.

## Files

- `src/lib.rs`: `Spec`, `command`; `src/portal.rs` (`app colours`); `src/verb.rs` (open, toggle, close, quit); `src/qs.rs` (which qs); `build.rs` (bakes `SPECTRA_QS_FALLBACK`); `src/tests.rs`.
- [`music: tools/build-test/app.sh`](https://github.com/spectra-org/music/blob/master/tools/build-test/app.sh): the 108 check (a window of another build quits).
