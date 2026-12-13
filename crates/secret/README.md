# spectra-secret

Secrets for whatever logs in somewhere: a `password_file`, else a `password_command`, else the keyring (Secret Service via oo7; attributes `service = "spectra"`, `account = <key>`). Never logged.

## How it works now

- One bus connection and one Secret Service session per `Keyring`, opened on first use and kept (`keyring/open.rs`): a client per call raced gnome-keyring's client table and aborted it. A failure other than `Locked` drops both and tries once more on new ones (a restarted daemon).
- `SecretStore` (port): `get`, `set`, `delete`, `wait_unlocked`; adapter `Keyring`; `store_new` for a new sign-in
- `resolve`, `from_file`, `from_command`: the config's file and command
- `SecretError::Locked`: a locked keyring. **A read never prompts (111):** services show "Waiting for the keyring to unlock" and go on after `wait_unlocked`; only a new sign-in (`store_new`) may prompt
- `wait_unlocked` follows the collection's signals, with a slow recheck as a fallback; at an autologin the lock screen's PAM run unlocks the keyring. `wake` (`keyring/wake.rs`) pings the Secret Service's bus name before that PAM run, so a crashed or not yet started gnome-keyring is activated and PAM can reach it (the daemon runs it when the lock screen sends `keyring_wake`).
- Tests: `FakeStore` (`locked()`, `unlock_now`, `prompts`); `keyring/fake_service.rs`, a fake Secret Service on a p2p connection; a real throwaway gnome-keyring: `tools/keyring-test/run.sh`
- Used by the calendar, music, home and vault apps, the accounts kit and the `spectra` binary.
- History: decisions 067 (the keyring for calendar logins), 111 (never prompt on a read; wait for the unlock) ([shell: docs/decisions](https://github.com/spectra-org/shell/blob/master/docs/decisions)).

A kit crate (117): no Spectra feature or app name in it; depends on `spectra-rt` (plus oo7 and zbus).

## Files

- `src/lib.rs`: the port, `resolve`, errors; `src/password.rs` (file and command); `src/fake.rs` (`FakeStore`).
- `src/keyring.rs` and `src/keyring/`: the oo7 adapter, `open.rs` (the kept connection and session), `wake.rs` (wakes the Secret Service before PAM), `fake_service.rs`, `tests.rs`, `bus_tests.rs`.
- `tools/keyring-test/run.sh`: the live check against a throwaway gnome-keyring on a private bus.
