#!/usr/bin/env bash
# Probe of the kit's AppWindow without Hyprland (KDE, GNOME): no fixed-size
# map, the remembered size and maximized state applied before the map, and
# saved on close; decorations (frame flag, WindowControls) per desktop. Isolated: offscreen, temp dirs, no D-Bus, no Hyprland.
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
# probe <name> <memory file> <expected substrings…> [-- VAR=value…]
probe() {
    local name=$1 mem=$2
    shift 2
    local want=() extra=()
    while [ $# -gt 0 ] && [ "$1" != -- ]; do
        want+=("$1")
        shift
    done
    [ $# -gt 0 ] && shift && extra=("$@")
    local out
    out=$(env -i "${extra[@]}" HOME="$rt/home" PATH="$PATH" LANG=C.UTF-8 XDG_RUNTIME_DIR="$rt" \
        XDG_CONFIG_HOME="$rt/c" XDG_STATE_HOME="$rt/s" XDG_CACHE_HOME="$rt/c" \
        PROBE_MEMORY="$mem" DBUS_SESSION_BUS_ADDRESS=disabled: QT_QPA_PLATFORM=offscreen \
        timeout 30 "$qs" -p "$rt/cfg/shell.qml" 2>&1 | grep -oE "PROBE.*|WARN.*|ERROR.*|TypeError.*|ReferenceError.*" | grep -v "hyprland.ipc\|hyprland socket" || true)
    out="$out FILE $(tr -d ' \n' 2>/dev/null <"$mem" || true)"
    local miss=""
    for w in "${want[@]}"; do
        [[ $out == *"$w"* ]] || miss="$miss $w"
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
# Decorations (179 WC1): auto is the app's own on a floating desktop, the
# desktop's on a tiling one (Hyprland's signature or XDG_CURRENT_DESKTOP).
probe "auto on KDE: frameless, our buttons" "" "PROBE chrome=app frameless=true controls=true" \
    -- XDG_CURRENT_DESKTOP=KDE
probe "auto on sway: the desktop's, no buttons" "" "PROBE chrome=system frameless=false controls=false width=0" \
    -- XDG_CURRENT_DESKTOP=sway
probe "auto on Hyprland: the desktop's, no buttons" "" "PROBE chrome=system frameless=false controls=false width=0" \
    -- HYPRLAND_INSTANCE_SIGNATURE=window-test-none XDG_CURRENT_DESKTOP=Hyprland
probe "system on KDE: framed, no buttons" "" "PROBE chrome=system frameless=false controls=false" \
    -- XDG_CURRENT_DESKTOP=KDE PROBE_DECORATIONS=system
probe "none: frameless, no buttons" "" "PROBE chrome=none frameless=true controls=false" \
    -- XDG_CURRENT_DESKTOP=KDE PROBE_DECORATIONS=none
probe "app on Hyprland: frameless, our buttons" "" "PROBE chrome=app frameless=true controls=true" \
    -- HYPRLAND_INSTANCE_SIGNATURE=window-test-none PROBE_DECORATIONS=app
exit $fail
