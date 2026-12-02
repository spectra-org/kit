# spectra-lint

The tree checks every Spectra repo runs on its own files (145): the monorepo's tests call it, and each exported repo runs the `spectra-lint` binary as its `lint` flake check (the kit builds it with plain rustc; std only).

## How it works now

- `qmldir`: every directory a QML file imports with `import "<dir>"` has a qmldir listing its types (Quickshell's `qs:@` URLs need it). An import into another repo (a `links.txt` link, made or not) is that repo's to check.
- `scroll`: a raw `Flickable`/`ListView`/`GridView` comes with a `WheelScroll` (091).
- `size`: a source file (Rust without its tests, QML, JS) has at most 500 lines (079).
- `imports`: a design never imports `Quickshell.Hyprland` (016); a module never imports another (shared ones aside).
- `pins`: the Cargo git dependency tags, the flake inputs' tags and both locks name one tag per Spectra repo (145); a local override in flake.lock is skipped.
- Exceptions: `tools/arch-allow.txt` (`size`, `hyprland`, `module-import`, `scroll` lines), a ratchet: an entry no longer needed fails too.
- What it reads: every top folder but `tools/`, `docs/`, `nix/` and dot folders; links are never followed.

## Files

- `src/lib.rs` (`check`: all of them), `src/main.rs` (`spectra-lint [<root>]`), one file per check, `src/allow.rs` (the list), `src/walk.rs` (which files).
