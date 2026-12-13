#!/usr/bin/env bash
# Probe of the kit's AppWindow without Hyprland (KDE, GNOME): no fixed-size
# map, the remembered size and maximized state applied before the map, and
# saved on close. Isolated: offscreen, temp dirs, no D-Bus, no Hyprland.
#   nix develop -c tools/window-test/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
qs=${QS:-$(command -v qs || true)}
[ -n "$qs" ] || {
    echo "run.sh: qs not found (run in nix develop or set QS)" >&2
    exit 1
}
rt=$(mktemp -d "${TMPDIR:-/tmp}/wint.XXXX")
trap 'rm -r -- "$rt"' EXIT
mkdir "$rt/cfg"
cp "$here/shell.qml" "$rt/cfg/"
ln -s "$repo/qml" "$rt/cfg/qml"

fail=0
# probe <name> <memory file> <expected substrings…>
probe() {
    local name=$1 mem=$2
    shift 2
    local out
    out=$(env -i HOME="$rt/home" PATH="$PATH" LANG=C.UTF-8 XDG_RUNTIME_DIR="$rt" \
        XDG_CONFIG_HOME="$rt/c" XDG_STATE_HOME="$rt/s" XDG_CACHE_HOME="$rt/c" \
        PROBE_MEMORY="$mem" DBUS_SESSION_BUS_ADDRESS=disabled: QT_QPA_PLATFORM=offscreen \
        timeout 30 "$qs" -p "$rt/cfg/shell.qml" 2>&1 | grep -oE "PROBE.*|WARN.*|ERROR.*|TypeError.*|ReferenceError.*" || true)
    out="$out FILE $(tr -d ' \n' <"$mem" 2>/dev/null || true)"
    local miss=""
    for want in "$@"; do
        [[ $out == *"$want"* ]] || miss="$miss $want"
    done
    if [ -n "$miss" ] || [[ $out == *ERROR* || $out == *Error* ]]; then
        echo "FAIL $name:$miss"
        echo "  $out"
        fail=1
    else
        echo "ok   $name"
    fi
}
probe "first open: preferred, not fixed, maximized on close" "$rt/new.json" \
    "PROBE open maximized=false fixed=false max=16777215 size=640x480 placed=true" "PROBE toggled maximized=true" \
    '"desktop":{"maximized":true'
echo '{"version":1,"last":"","monitors":{},"desktop":{"maximized":true,"w":900,"h":700}}' >"$rt/max.json"
probe "left maximized: opens maximized at its normal size" "$rt/max.json" \
    "PROBE open maximized=true fixed=false max=16777215 size=900x700" "PROBE toggled maximized=false" \
    '"desktop":{"maximized":false,"w":900,"h":700}'
exit $fail
