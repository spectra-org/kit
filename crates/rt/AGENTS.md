# crates/rt: notes for agents
Read the root AGENTS.md first; this file adds the rules for crates/rt. Tier: stable.

## Rules
- `spectra-rt` (071, own crate since 083): the async runtime facade over smol (spawn, time, sync, `JoinSet`, `select!`). Crates use `spectra_core::rt` (or `spectra_rt` in the apps), never a runtime crate directly.
- Tests use `#[spectra_core::rt::test]` / `#[spectra_rt::test]` (real time) or `(paused)` (virtual clock, jumps to the next timer when idle).
- A kit crate (117): no Spectra feature or app name in it; depends on the smol family and `spectra-macros` only. The apps use it.
- Names and meanings follow tokio's; add a missing piece here rather than pulling a runtime crate into a feature.

## Gotchas
- `JoinHandle` detaches on drop (tokio's way), it does not cancel; use `JoinSet` to own tasks.
- `time::Instant` follows the test clock: under `(paused)` compare with `rt::time::Instant`, not `std::time::Instant`.
- broadcast lags (`RecvError::Lagged`) like tokio's: handle it, don't treat it as closed.
- A feature only in `[dev-dependencies]` builds every crate twice (109): keep dev and normal features the same.

## Live test
1. `cargo test -p spectra-rt`.
2. `cargo test --workspace` (every async test runs on it).
3. `grep -l smol */*/Cargo.toml apps/*/crates/*/Cargo.toml`: only `crates/rt`.
Details: [shell: docs/running.md](https://github.com/spectra-org/shell/blob/master/docs/running.md) (no entry; the kit has no runtime behaviour of its own).
