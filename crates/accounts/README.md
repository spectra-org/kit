# spectra-accounts

The accounts kit (106): accounts live in the app, not in the config.

## How it works now

- `store`: `<state>/<app>/accounts.json` (versioned, watched), written by the app only
- `shared`: the shared accounts, `<state>/spectra/accounts.json` (174 NC1; `version` 1, watched; server, user, display name, keyring ref `spectra/<name>` or a config's `password_file`/`password_command`; never a secret). Every app reads it; only the app that owns the kind and a sign-in the user shared write it. A newer `version` is refused, never overwritten. A config declares one with `SharedFile::declare` (locked, as 106). An app account that uses it names it in its `shared` field (`Stored::using_shared`) and holds no login; `secret::account_ref`/`account_login` resolve its secret, `AccountView.shared` shows it; files without the field load unchanged.
- `merge`: config accounts are optional; they win for the fields they set, which the app shows locked ("managed by config")
- `adopt`: accounts that only lived in the config are copied into the app once (logged "moved N account(s)"); accounts lost before adoption come back once from a `<file>.hm-backup`/`.bak` next to the config
- `flow::LoginFlow` (port): password, token, browser, device flow, 2FA code; login vs unlock
- `flow::login_v2`: Nextcloud Login Flow v2 (moved from calendar), behind an HTTP port (`Post`): `begin`, `poll`, `wait`, the `LoginV2` flow. It never opens a browser: the login page is a `Step::Browser` the UI opens on the user's press.
- `flow::share`: `keep_shared` keeps a sign-in as the shared account (secret once under `spectra/<name>`, the app account names it), `use_shared` adds an app account using an existing one (no sign-in)
- `check::ConnectionTest` (port), `secret`: secret refs into `spectra-secret`
- `wire`: the shapes every app's protocol shares (actions `account_add/test/login/answer|paste/cancel/logout/remove` on each service socket)
- Feature `runtime` (default): the async parts and the keyring. An app's core crate uses `default-features = false` (model, store, merge, wire only).
- QML side: `qml/modules/accounts` (`accounts.js`, the words) and `qml/designs/minimal/accounts` (the Accounts page: list + detail, rows, avatar, banner, facts with locks, steps, test result, wait; has a qmldir), linked into the music, calendar, home and vault apps.
- QML, shared accounts and the vault: `qml/modules/accounts` `SharedAccounts` (the shared file, read-only) and `VaultFill` (the vault link; `accounts.js` `fillRequest`, and `fillPage`: the form's server as the window's page for the vault's autofill, sent by every `AccountServiceAdd` (`fillPage`, default `formValues.url`)); `designs/minimal/accounts` `AccountSharedChoice` (NA2), `AccountShareBox` ("Let my other apps use this account"), `AccountVaultFill` (173 VS1, in `AccountUserPass` with `fillClass` (default `Quickshell.appId`, the window's class) and `fillUrl`; while it shows, the user field goes full width with the button beside it and the password under it), `AccountDetailFrame.actionsShown` (false: no Sign in / Sign out / Remove, for an account that uses a shared one; the app shows its own), `AccountServiceAdd.opensBrowser` (the page opens once, on the press).
- Used by the music, calendar, home and vault apps.
- History: decisions 106 (accounts in the app), 113 (the steps' keys, focus and auto-advance), 173 (fill from the vault, VS1/VA1), 174 (the shared Nextcloud account, NC1/NA1/NA2) ([shell: docs/decisions](https://github.com/spectra-org/shell/blob/master/docs/decisions)).

A kit crate (117): no Spectra feature or app name in it; depends on `spectra-rt` and `spectra-secret`.

## Files

- `src/model.rs`, `src/store.rs` + `store/` (file, watch), `src/shared.rs` (the shared file), `src/merge.rs`, `src/adopt.rs` + `adopt/` (start, earlier, restore), `src/flow.rs` + `flow/` (`LoginFlow`, the run, `login_v2`, `share`), `src/check.rs`, `src/secret.rs`, `src/wire.rs`.
- `qml/modules/accounts/`, `qml/designs/minimal/accounts/`: the QML kit.
- `tools/accounts-probe/run.sh [<outdir>]`: the shared choice, the share box, the shared file (a newer version reads as none) Fill from vault against a fake vault socket (the form 620 wide: side by side without the button, stacked with it) and a detail frame with `actionsShown` off, off-screen.
- `tools/accounts-form-probe/run.sh [<outdir>]`: the add form's checks per field: a problem (accounts.js `nameProblem`, `urlProblem`) shows under its field, the field ringed, once it was left or Next was pressed; Next stays on the step; a service error that belongs to a field (`bad_name`, `taken`, `bad_url`) shows there, any other below the form.
- `tools/accounts-tab-probe/run.sh`: Tab and Shift+Tab on each add step (kinds, server with every shared piece, sign-in) and a detail frame: the stops in visual order, none hidden or disabled, the first field (or the picked choice) focused on opening, Enter on the last field submits, Esc goes back. Tab stops: every `Field` (`tabStop`), the kind tiles and shared choices (`ListRow.tabStop`), "Continue without testing", a `Segmented` with `tabStop`.
- [`shell: tools/accounts-keys-test`](https://github.com/spectra-org/shell/blob/master/tools/accounts-keys-test): keys probe for the steps (the music and vault add steps); gallery pages MusicAccounts, CalendarAccounts, HomeAccounts, VaultAccounts.
