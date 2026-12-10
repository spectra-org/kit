#!/usr/bin/env bash
# Probe of the accounts kit's shared-account and vault-fill pieces (174
# NA2, 173 VS1): AccountSharedChoice, AccountShareBox, SharedAccounts (the
# file, watched; a newer version reads as none) and AccountUserPass's
# "Fill from vault" (hidden without a vault; with a fake vault socket in
# the probe itself: shown, the form stacked, and a press sends one
# fill_request; a VaultFill with a page tells it the page, fill_page), and
# AccountDetailFrame with actionsShown off. Prints
# PROBE lines; with an output dir also a picture (probe.png). Isolated: a
# private Xvfb (-nolisten unix), temporary XDG dirs and socket, no D-Bus,
# no real vault.
#   nix develop -c tools/accounts-probe/run.sh [<outdir>]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
out=${1:-}
qs=${QS:-$(command -v qs || true)}
[ -n "$qs" ] || {
    echo "run.sh: qs not found (run in nix develop or set QS)" >&2
    exit 1
}
. "$repo/tools/lib/xvfb.sh"
rt=$(mktemp -d "${TMPDIR:-/tmp}/accp.XXXX")
xpid=""
cleanup() {
    [ -n "$xpid" ] && {
        kill "$xpid" 2>/dev/null || true
        wait "$xpid" 2>/dev/null || true
    }
    rm -r -- "$rt"
}
trap cleanup EXIT
mkdir -p "$rt/s/spectra"
# Quickshell loads only files inside its config folder: the probe and a
# link to the kit's QML.
mkdir "$rt/cfg"
cp "$here/shell.qml" "$rt/cfg/"
ln -s "$repo/qml" "$rt/cfg/qml"
cat >"$rt/s/spectra/accounts.json" <<'JSON'
{"version": 1, "accounts": [{"name": "nextcloud", "kind": "nextcloud",
 "url": "https://cloud.example.org", "user": "alice",
 "display_name": "Alice Example", "secret": "spectra/nextcloud"}]}
JSON
xvfb_up 1200x900x24 "$rt/xvfb.log"
xpid=$XVFB_PID
env -i HOME="$HOME" PATH="$PATH" LANG="${LANG:-C.UTF-8}" XDG_RUNTIME_DIR="$rt" XDG_CACHE_HOME="$rt/c" \
    XDG_STATE_HOME="$rt/s" DISPLAY="$XVFB_DISPLAY" QT_QPA_PLATFORM=xcb LIBGL_ALWAYS_SOFTWARE=1 \
    SPECTRA_SOCKET="$rt/probe.sock" SPECTRA_FONT_DIR="${SPECTRA_FONT_DIR:-$repo/qml/assets/fonts}" \
    PROBE_OUT="${out:+$(cd "$out" && pwd)/probe.png}" \
    timeout 60 "$qs" -p "$rt/cfg/shell.qml" >"$rt/log" 2>&1 || true
grep -E "PROBE|WARN|ERROR|TypeError|ReferenceError" "$rt/log" |
    grep -vE "DBus|HYPRLAND|wl_display|IPC server" || true
