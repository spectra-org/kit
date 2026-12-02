# crates/macros: notes for agents
Read the root AGENTS.md first; this file adds the rules for crates/macros. Tier: stable.

## Rules
- `spectra-macros`, the `#[rt::test]` attribute (plain proc_macro, no syn). Keep it so: no syn, quote or other dependency (build speed, 109).
- Used only through `spectra_rt::test` / `spectra_core::rt::test`, never imported directly.
- A kit crate (117): no Spectra feature or app name in it.
- Keep `[profile.dev.package.spectra-macros] debug = false` in the workspace Cargo.toml: a proc-macro member without it builds every crate twice (109).

## Gotchas
- The item keeps its tokens and spans; only the `async` keyword is dropped and the body wrapped, so compile errors point at the test's own lines.
- `(paused)` is the only argument; anything else is a compile error.

## Live test
1. `cargo test -p spectra-rt` (its tests use both forms).
2. `cargo test --workspace`.
3. `ls <target>/debug/deps/*.rlib`: each crate once.
Details: [shell: docs/running.md](https://github.com/spectra-org/shell/blob/master/docs/running.md) (no entry; a build-time kit).
