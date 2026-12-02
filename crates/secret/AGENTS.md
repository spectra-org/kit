# crates/secret: notes for agents
Read the root AGENTS.md first; this file adds the rules for crates/secret. Tier: stable.

## Rules
- `spectra-secret`, the keyring (oo7) and `password_file` / `password_command`; used by calendar, music, home, vault (and the accounts kit). A kit crate (117, on `spectra-rt` only of ours): no Spectra feature or app name in it.
- **Never prompt on a read (111, you):** `get`/`set`/`delete` never call Unlock; a locked keyring is `SecretError::Locked`, services show the account status `keyring` ("Waiting for the keyring to unlock") and go on by themselves after `wait_unlocked()` (the lock screen's PAM run unlocks it at an autologin). Only a new sign-in may prompt: store it with `store_new`.
- **Never read or write the user's keyring**, in tests or live checks. Tests: `FakeStore::locked()` (+ `unlock_now`, `prompts`), and `keyring/fake_service.rs` (a fake Secret Service on a p2p connection) for the oo7 path; a real throwaway gnome-keyring: `tools/keyring-test/run.sh` (usage in the file).
- Never log or print a secret (also not in errors or Debug output).

## Gotchas
- Order: `password_file`, else `password_command`, else the keyring. Keyring attributes `service = "spectra"`, `account = <key>` (keys like `music/<name>`, `home/<name>`, a calendar account's name).
- `password_file` should live outside the Nix store (sops-nix, agenix); a store path warns.
- `wake()` exists because pam_gnome_keyring only unlocks a running daemon; the daemon runs it when the lock screen sends `keyring_wake`, before its PAM run.
- `tools/keyring-test/run.sh` must run under a private dbus-run-session with WAYLAND_DISPLAY, DISPLAY and HYPRLAND_INSTANCE_SIGNATURE unset; an unset DBUS_SESSION_BUS_ADDRESS falls back to the real bus.

## Live test
1. `cargo test -p spectra-secret`.
2. `env -u WAYLAND_DISPLAY -u DISPLAY -u HYPRLAND_INSTANCE_SIGNATURE nix shell --inputs-from . nixpkgs#dbus nixpkgs#gnome-keyring nixpkgs#libsecret -c dbus-run-session -- nix develop -c tools/keyring-test/run.sh`.
3. Look for: the read returns Locked with no prompt, the unlock is seen within 5 s.
Details: [shell: docs/running.md](https://github.com/spectra-org/shell/blob/master/docs/running.md) (accounts).
