#!/usr/bin/env bash
# Keyboard probe of the accounts kit's add steps and detail frame: on each
# page (the kinds, the server with the shared choice, user, password, Fill
# from vault, the proxy and the share box, the sign-in, a detail) it walks
# Tab and Shift+Tab (Qt's own focus chain) and fails unless the stops are
# the expected ones, in visual order (top to bottom, left to right), all
# shown and enabled, and the page's first field had the focus when it
# opened. Prints PROBE lines; exits 1 on a failure. Isolated: a private
# Xvfb (-nolisten unix), temporary XDG dirs and socket, no D-Bus, no vault.
#   nix develop -c tools/accounts-tab-probe/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
qs=${QS:-$(command -v qs || true)}
[ -n "$qs" ] || {
    echo "run.sh: qs not found (run in nix develop or set QS)" >&2
    exit 1
}
. "$repo/tools/lib/xvfb.sh"
rt=$(mktemp -d "${TMPDIR:-/tmp}/acctab.XXXX")
xpid=""
cleanup() {
    [ -n "$xpid" ] && {
        kill "$xpid" 2>/dev/null || true
        wait "$xpid" 2>/dev/null || true
    }
    rm -r -- "$rt"
}
trap cleanup EXIT
mkdir -p "$rt/s/spectra" "$rt/cfg"
cp "$here/shell.qml" "$rt/cfg/"
ln -s "$repo/qml" "$rt/cfg/qml"
xvfb_up 1200x900x24 "$rt/xvfb.log"
xpid=$XVFB_PID
env -i HOME="$HOME" PATH="$PATH" LANG="${LANG:-C.UTF-8}" XDG_RUNTIME_DIR="$rt" XDG_CACHE_HOME="$rt/c" \
    XDG_STATE_HOME="$rt/s" DISPLAY="$XVFB_DISPLAY" QT_QPA_PLATFORM=xcb LIBGL_ALWAYS_SOFTWARE=1 \
    SPECTRA_SOCKET="$rt/probe.sock" SPECTRA_FONT_DIR="${SPECTRA_FONT_DIR:-$repo/qml/assets/fonts}" \
    timeout 60 "$qs" -p "$rt/cfg/shell.qml" >"$rt/log" 2>&1 || true
grep -E "PROBE|WARN|ERROR|TypeError|ReferenceError" "$rt/log" |
    grep -vE "DBus|HYPRLAND|wl_display|IPC server" || true
grep -q "PROBE done" "$rt/log" || {
    echo "accounts-tab-probe: the probe did not finish" >&2
    exit 1
}
if grep -q "PROBE FAIL" "$rt/log"; then
    echo "accounts-tab-probe: FAILED" >&2
    exit 1
fi
echo "accounts-tab-probe: ok"
