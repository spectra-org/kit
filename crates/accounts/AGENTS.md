# crates/accounts: notes for agents
Read the root AGENTS.md first; this file adds the rules for crates/accounts. Tier: stable.

## Rules
- `spectra-accounts` (106), the accounts kit: accounts live in each app's `<state>/<app>/accounts.json` (store, watched), config accounts optional, merged and locked ("managed by config"), one-time adoption, secret refs, ports `LoginFlow` (password, token, browser, device flow, 2FA code; login vs unlock) and `ConnectionTest`, wire shapes.
- Kit crate (117, on `spectra-rt` + `spectra-secret`): no Spectra feature or app name in it. Core crates use `default-features = false` (no runtime).
- QML kit: `qml/modules/accounts` (accounts.js words) and `qml/designs/minimal/accounts` (AccountsPage list + detail, rows, avatar, banner, facts with locks, steps, test result, wait; has a qmldir: linked apps need it), linked into [music](https://github.com/spectra-org/music), [calendar](https://github.com/spectra-org/calendar), [home](https://github.com/spectra-org/home) and [vault](https://github.com/spectra-org/vault).
- **Config files are for looks and behaviour, not logins.** Never write the config; `login` CLIs write `accounts.json` (and the keyring), a name the config declares only gets its keyring entry.
- Secrets never go into `accounts.json`: only refs into `spectra-secret` (keyring keys unchanged: `music/<name>`, calendar `<name>`, `home/<name>`).
- Never contact a real server or the user's keyring in tests: fakes, `FakeStore`, local servers.
- **The shared file** (`<state>/spectra/accounts.json`, 174): every app may read it; only the app that owns the kind and a sign-in the user shared (`flow::share`) write it. Never a secret in it; a change that breaks a reader bumps `shared::VERSION` (readers refuse a newer one). Apps must work fully without a shared account (you: "dont have it only possible that way"): "Sign in separately" stays a whole path.
- **No browser by itself (174, you):** a flow only returns the login page (`Step::Browser`); the UI opens it on Continue or "Open the page again" (`AccountServiceAdd.opensBrowser`), a CLI only when the user ran it. Never from a service, a timer or a state change the user didn't cause.
- **Form checks per field:** an add form's problems sit under the field that caused them, in plain words ("Give the account a name"), shown once the field was left or on Next (`AccountServiceAdd.fieldProblems`, `AccountFormField.problem`); only errors that belong to no field go below the form.
- **Fill from vault (173 VS1, VA1):** a form sends the vault only `fill_request {class, url, app?}` (`accounts.js` `fillRequest`, one place), from the window's own qs process (`VaultFill`; the vault checks the sender against the focused window, so never relay it through a service), after focusing the user field (the vault types user, Tab, password there, no Enter). Only `done`/`failed` (`op` `fill_request`) come back, after the whole fill; `cancelled` shows nothing, an older vault answers nothing (a 3 min quiet timeout). No secret ever comes back over a socket. The button shows only while the vault answers and never starts it.

## Gotchas
- Config accounts win for the fields they set; removed from the config they leave the app (the keyring entry stays until Sign out).
- Adoption runs once at service start where the app ran before; accounts lost when home-manager replaced the file come back once from `<file>.hm-backup`/`.bak` (logged "brought back N account(s)").
- An app is on where installed unless its config sets `enable`; with zero accounts every app opens on Add account, never a console hint.
- Home uses only the first usable account (no switch).
- The QML pages are shared by links: an edit here changes all four apps at once (and the running shell hot-reloads it).
- An account using a shared one: its sign-out and remove act on the app only (never `secret::sign_out` on the shared key); signing out the shared account is the owning app's ("Sign out everywhere", `shared::used_by` says which apps).
- `ServiceLink` to the vault retries every 5 s while a form is open; without a vault Quickshell logs a socket warning per try.

## Live test
1. `cargo test -p spectra-accounts`.
   Shared pieces: `nix develop -c tools/accounts-probe/run.sh [<outdir>]` (PROBE lines; look at `probe.png`). The add form's checks per field: `nix develop -c tools/accounts-form-probe/run.sh [<outdir>]` (`form.png`).
2. `nix develop -c spectra-org/shell/tools/accounts-keys-test/run.sh`; gallery `nix develop -c spectra-org/shell/tools/gallery/render.sh <out> all MusicAccounts,CalendarAccounts,HomeAccounts,VaultAccounts`.
3. `nix develop -c spectra-org/shell/tools/music-accounts-test/onboard.sh` (empty config and state → Add account → library; local navidrome, throwaway gnome-keyring on a private bus).
Details: [shell: docs/running.md](https://github.com/spectra-org/shell/blob/master/docs/running.md) (accounts).
