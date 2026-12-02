# spectra-build

Which build of a binary runs (108). A service says it in `hello` (`exe`: the real executable, `build`: its inode and change time); a client compares that with the binary it would start and has another install replaced (after `home-manager switch` the daemon is new while an old service still answers).

## How it works now

- `Build::of_binary`, `real_exe`: sees through Nix wrappers (`bin/x` → `bin/.x-wrapped`)
- `compare` → `Diff::Other` (another install: always replaced), `Diff::Rebuilt` (same path, new file: the caller decides), `Diff::Unknown` (never replaced)
- `why`: the reason to replace (another protocol version, another install, a rebuild the caller wants replaced), or none
- `Once`: ask once per mismatch (a new service that differs too is left as it is)
- How the callers replace: music hands over (`serve --take-over`, playback goes on); calendar and home are sent `quit` and started again; app windows of another build quit when the new one opens (`spectra-qsapp`). The vault unit restarts on a switch instead.
- Used by the daemon's app clients and the app services (via `spectra-servicekit`).
- History: decision 108 (updates take effect; addendum: the music unit's reload hand-over) ([shell: docs/decisions](https://github.com/spectra-org/shell/blob/master/docs/decisions)).

A kit crate (117): std only, no Spectra feature or app name in it.

## Files

- `src/lib.rs`: `Build`, `real_exe`, `compare`, `Diff`, `why`, `Once`; `src/tests.rs`.
- [`music: tools/build-test`](https://github.com/spectra-org/music/blob/master/tools/build-test) (`run.sh`, `service.sh`, `app.sh`): two installs in temp dirs, end to end; the NixOS VM check `vm-music-switch` (a switch while music plays).
