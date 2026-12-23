# crates/lint: notes for agents
Read the root AGENTS.md first; this file adds the rules for crates/lint. Tier: stable.

## Rules
- A kit crate (117): std only (the kit's flake builds the binary with plain rustc, no Cargo.lock), no Spectra feature or app name in it.
- One implementation for every repo (145): the monorepo's `spectra-org/shell/crates/spectra/tests{qmldir,scroll_views,size_imports}.rs` call it, the exported repos run the binary as the `lint` flake check. Repo-specific rules (which feature crate may use which) stay in that repo's tests.
- `window.rs` (WC1): an `AppWindow` needs a `WindowControls` in its tree (or `decorations: "system"`), else a floating desktop (KDE, GNOME) leaves the window without move, minimize, maximize and close; found through the QML type names (a file per type), so it is a heuristic: a window whose controls are made by a type from another repo is a `window` line in arch-allow.txt.
- Exceptions go in `tools/arch-allow.txt`, never in the code; the export gives each repo the lines for its own files.

## Live test
1. `cargo test -p spectra-lint`.
2. `cargo test -p spectra --test all qmldir scroll size`.
3. `cargo run -q -p spectra-lint -- .` exits 0; add a raw `ListView {}` to a design file and it fails (then revert).
