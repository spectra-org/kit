# spectra-rt

The async runtime facade (071): one front over the smol family, so no crate names a runtime and it can be swapped here. Names and meanings follow tokio's.

## How it works now

- `spawn`, `spawn_blocking`, `block_on`, `JoinHandle` (detaches on drop), `JoinSet`, `select!`
- `sync`: broadcast (lagging), mpsc, oneshot, watch, `Notify`, an async `Mutex` (held across an await)
- `time`: `sleep`, `timeout`, `interval`, `Instant` (follows the test clock)
- `io` (with `Async` for a raw fd), `net` (Unix, TCP), `process`, `fs`, `future`, `stream`
- `wakes`: debug counters per wake source (timers count by call site when they fire); off until `enable`, then one atomic load per count (146)
- `#[spectra_rt::test]` (real time) and `#[spectra_rt::test(paused)]` (virtual clock: jumps to the next timer when nothing can run), from `spectra-macros`
- Used by every Spectra crate (through `spectra_core::rt`) and every app service (as `spectra_rt`).
- History: decisions 071 (smol instead of tokio), 083 (its own crate, for the apps), 117 (a kit crate) ([shell: docs/decisions](https://github.com/spectra-org/shell/blob/master/docs/decisions)).

A kit crate (117): no Spectra feature or app name in it; depends on the smol family (`smol`, `event-listener`, `parking`) and `spectra-macros` only.

## Files

- `src/lib.rs`: the public names; `src/exec.rs` (executor, spawn, block_on), `src/join.rs` (`JoinSet`), `src/select.rs` (`select!`), `src/time.rs` (timers, the paused clock), `src/sync/` (broadcast, mpsc, oneshot, watch, notify), `src/wakes.rs` (the debug wake counters).
- `src/tests.rs`: the facade's own tests.
