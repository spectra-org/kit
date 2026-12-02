# spectra-accounts

The accounts kit (106): accounts live in the app, not in the config.

## How it works now

- `store`: `<state>/<app>/accounts.json` (versioned, watched), written by the app only
- `merge`: config accounts are optional; they win for the fields they set, which the app shows locked ("managed by config")
- `adopt`: accounts that only lived in the config are copied into the app once (logged "moved N account(s)"); accounts lost before adoption come back once from a `<file>.hm-backup`/`.bak` next to the config
- `flow::LoginFlow` (port): password, token, browser, device flow, 2FA code; login vs unlock
- `check::ConnectionTest` (port), `secret`: secret refs into `spectra-secret`
- `wire`: the shapes every app's protocol shares (actions `account_add/test/login/answer|paste/cancel/logout/remove` on each service socket)
- Feature `runtime` (default): the async parts and the keyring. An app's core crate uses `default-features = false` (model, store, merge, wire only).
- QML side: `qml/modules/accounts` (`accounts.js`, the words) and `qml/designs/minimal/accounts` (the Accounts page: list + detail, rows, avatar, banner, facts with locks, steps, test result, wait; has a qmldir), linked into the music, calendar, home and vault apps.
- Used by the music, calendar, home and vault apps.
- History: decisions 106 (accounts in the app), 113 (the steps' keys, focus and auto-advance) ([shell: docs/decisions](https://github.com/spectra-org/shell/blob/master/docs/decisions)).

A kit crate (117): no Spectra feature or app name in it; depends on `spectra-rt` and `spectra-secret`.

## Files

- `src/model.rs`, `src/store.rs` + `store/` (file, watch), `src/merge.rs`, `src/adopt.rs` + `adopt/` (start, earlier, restore), `src/flow.rs` + `flow/` (`LoginFlow`, the run), `src/check.rs`, `src/secret.rs`, `src/wire.rs`.
- `qml/modules/accounts/`, `qml/designs/minimal/accounts/`: the QML kit.
- [`shell: tools/accounts-keys-test`](https://github.com/spectra-org/shell/blob/master/tools/accounts-keys-test): keys probe for the steps (the music and vault add steps); gallery pages MusicAccounts, CalendarAccounts, HomeAccounts, VaultAccounts.
