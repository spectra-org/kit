#!/usr/bin/env bash
# spectra-secret against a real, throwaway gnome-keyring on a private
# bus. Stores an item, locks the login collection, runs the ignored test
# `live_gnome_keyring_unlock_is_seen` (a read: Locked, no prompt; then
# wait_unlocked); the test unlocks it ~2 s later without a prompt, as the
# lock screen's PAM run would (gnome-keyring's UnlockWithMasterPassword). The test
# passes when the unlock is seen within 5 s (a signal, not the 30 s
# recheck). Never the user's keyring or session bus:
#   env -u WAYLAND_DISPLAY -u DISPLAY -u HYPRLAND_INSTANCE_SIGNATURE \
#     nix shell --inputs-from . nixpkgs#dbus nixpkgs#gnome-keyring nixpkgs#libsecret \
#       -c dbus-run-session -- nix develop -c tools/keyring-test/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
[ -n "${DBUS_SESSION_BUS_ADDRESS:-}" ] || {
    echo "keyring-test: run under dbus-run-session" >&2
    exit 1
}
[ -z "${WAYLAND_DISPLAY:-}${DISPLAY:-}${HYPRLAND_INSTANCE_SIGNATURE:-}" ] || {
    echo "keyring-test: unset WAYLAND_DISPLAY, DISPLAY, HYPRLAND_INSTANCE_SIGNATURE" >&2
    exit 1
}
t=$(mktemp -d "${TMPDIR:-/tmp}/kwt.XXXX")
pids=()
cleanup() {
    for p in "${pids[@]}"; do kill "$p" 2>/dev/null || true; done
    wait 2>/dev/null || true
    rm -r -- "$t"
}
trap cleanup EXIT
mkdir -p "$t/run" "$t/data"
chmod 700 "$t/run"
common=(HOME="$t" PATH="$PATH" LANG="${LANG:-C.UTF-8}" XDG_RUNTIME_DIR="$t/run"
    XDG_DATA_HOME="$t/data" DBUS_SESSION_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS")
pw=kwtest
printf '%s' "$pw" | env -i "${common[@]}" gnome-keyring-daemon --unlock --components=secrets --daemonize >"$t/gkr.env" 2>"$t/gkr.log"
owned() {
    env -i "${common[@]}" dbus-send --session --print-reply --dest=org.freedesktop.DBus \
        /org/freedesktop/DBus org.freedesktop.DBus.NameHasOwner string:org.freedesktop.secrets |
        grep -q 'boolean true'
}
for _ in $(seq 50); do
    owned && break
    sleep 0.1
done
owned || {
    echo "keyring-test: gnome-keyring did not take the bus name" >&2
    cat "$t/gkr.log" >&2
    exit 1
}
printf 'pw' | env -i "${common[@]}" secret-tool store --label=test service spectra account music/home
env -i "${common[@]}" dbus-send --session --print-reply --dest=org.freedesktop.secrets \
    /org/freedesktop/secrets org.freedesktop.Secret.Service.Lock \
    array:objpath:/org/freedesktop/secrets/collection/login >/dev/null
bin=$(cd "$repo" && cargo test -p spectra-secret --lib --no-run --message-format=json 2>/dev/null |
    sed -n 's/.*"executable":"\([^"]*\)".*/\1/p' | tail -1)
status=0
env -i "${common[@]}" SPECTRA_KEYRING_TEST=1 \
    "$bin" live_gnome_keyring --ignored --nocapture >"$t/test.log" 2>&1 || status=$?
grep -E "keyring-test:|test result|panicked" "$t/test.log" || cat "$t/test.log"
exit "$status"
