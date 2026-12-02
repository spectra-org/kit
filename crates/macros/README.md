# spectra-macros

The `#[test]` attribute of `spectra-rt`: turns an `async fn` test into a plain `#[test]` on the Spectra runtime; `#[test(paused)]` runs it on the virtual clock.

## How it works now

- Plain `proc_macro`, no syn (build speed, 109): the item keeps its tokens and spans; only `async` goes and the body is wrapped.
- Use it as `spectra_rt::test` or `spectra_core::rt::test`, never directly.
- The workspace builds it with `debug = false` (`[profile.dev.package.spectra-macros]`), so the proc-macro does not make every crate build twice.
- History: decisions 071 (the runtime and its test attribute), 109 (no syn, build speed) ([shell: docs/decisions](https://github.com/spectra-org/shell/blob/master/docs/decisions)).

A kit crate (117): no Spectra feature or app name in it.

## Files

- `src/lib.rs`: the attribute.
