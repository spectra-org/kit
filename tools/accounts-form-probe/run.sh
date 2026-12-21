#!/usr/bin/env bash
# Probe of the add form's checks per field (AccountServiceAdd with
# AccountFormField): nothing shows before a field was left or Next was
# pressed; Next with an empty name stays on the step and marks the name
# field with plain words under it (not the form's error line); a server's
# `bad_name`/`bad_url` lands under its field; a form error stays below.
# Prints PROBE lines; with an output dir also a picture (form.png).
# Isolated: a private Xvfb (-nolisten unix), temporary XDG dirs, no D-Bus.
#   nix develop -c tools/accounts-form-probe/run.sh [<outdir>]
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
rt=$(mktemp -d "${TMPDIR:-/tmp}/accf.XXXX")
xpid=""
cleanup() {
    [ -n "$xpid" ] && {
        kill "$xpid" 2>/dev/null || true
        wait "$xpid" 2>/dev/null || true
    }
    rm -r -- "$rt"
}
trap cleanup EXIT
# Quickshell loads only files inside its config folder.
mkdir "$rt/cfg"
cp "$here/shell.qml" "$rt/cfg/"
ln -s "$repo/qml" "$rt/cfg/qml"
xvfb_up 1200x900x24 "$rt/xvfb.log"
xpid=$XVFB_PID
env -i HOME="$HOME" PATH="$PATH" LANG="${LANG:-C.UTF-8}" XDG_RUNTIME_DIR="$rt" XDG_CACHE_HOME="$rt/c" \
    XDG_STATE_HOME="$rt/s" DISPLAY="$XVFB_DISPLAY" QT_QPA_PLATFORM=xcb LIBGL_ALWAYS_SOFTWARE=1 \
    SPECTRA_SOCKET="$rt/probe.sock" SPECTRA_FONT_DIR="${SPECTRA_FONT_DIR:-$repo/qml/assets/fonts}" \
    PROBE_OUT="${out:+$(cd "$out" && pwd)/form.png}" \
    timeout 60 "$qs" -p "$rt/cfg/shell.qml" >"$rt/log" 2>&1 || true
grep -E "PROBE|WARN|ERROR|TypeError|ReferenceError" "$rt/log" |
    grep -vE "DBus|HYPRLAND|wl_display|IPC server|vault" || true
