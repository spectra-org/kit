#!/usr/bin/env bash
# Probe of the kit's desktop colours (179): Theme without Spectra's
# theme.json follows a fake KDE scheme (kdeglobals in a temp config dir) or
# a fake portal helper (SPECTRA_APP_BIN, a script printing its line);
# Spectra's theme.json still wins; `[theme] source` (SPECTRA_THEME_SOURCE)
# overrides. Isolated: offscreen, temp XDG dirs, no D-Bus at all
# (DBUS_SESSION_BUS_ADDRESS=disabled:), never the user's kdeglobals.
#   nix develop -c tools/desktop-colours-test/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
qs=${QS:-$(command -v qs || true)}
[ -n "$qs" ] || {
    echo "run.sh: qs not found (run in nix develop or set QS)" >&2
    exit 1
}
rt=$(mktemp -d "${TMPDIR:-/tmp}/dcol.XXXX")
trap 'rm -r -- "$rt"' EXIT
mkdir "$rt/cfg" "$rt/kde" "$rt/plain" "$rt/none" "$rt/spectra" "$rt/spectra/spectra"
cp "$here/shell.qml" "$rt/cfg/"
ln -s "$repo/qml" "$rt/cfg/qml"
# Breeze Dark, the groups the mapping reads.
cat >"$rt/kde/kdeglobals" <<'INI'
[Colors:Button]
BackgroundNormal=41,44,48

[Colors:Selection]
BackgroundNormal=61,174,233
ForegroundNormal=252,252,252

[Colors:View]
BackgroundNormal=20,22,24
ForegroundInactive=161,169,177
ForegroundNegative=218,68,83
ForegroundNeutral=246,116,0
ForegroundNormal=252,252,252
ForegroundPositive=39,174,96
ForegroundVisited=155,89,182

[Colors:Window]
BackgroundNormal=32,35,38
INI
cat >"$rt/portal" <<'SH'
#!/bin/sh
[ "$1 $2" = "app colours" ] || exit 2
echo '{"dark":true,"accent":"#3daee9"}'
exec cat >/dev/null
SH
chmod +x "$rt/portal"
printf "[General]\nColorScheme=BreezeDark\n" >"$rt/plain/kdeglobals"
echo '{"version":1,"scheme":"spectra-test","mode":"dark","colours":{"surface":"#102030","primary":"#ff8800"}}' \
    >"$rt/spectra/spectra/theme.json"

fail=0
# probe <name> <XDG_STATE_HOME> <desktop> <source> <expected substrings…>
probe() {
    local name=$1 state=$2 desktop=$3 source=$4
    shift 4
    local out
    out=$(env -i HOME="$rt/home" PATH="$PATH" LANG=C.UTF-8 XDG_RUNTIME_DIR="$rt" \
        XDG_CONFIG_HOME="${CFG:-$rt/kde}" XDG_STATE_HOME="$state" XDG_CACHE_HOME="$rt/c" \
        XDG_CURRENT_DESKTOP="$desktop" SPECTRA_THEME_SOURCE="$source" SPECTRA_APP_BIN="$rt/portal" \
        DBUS_SESSION_BUS_ADDRESS=disabled: QT_QPA_PLATFORM=offscreen \
        timeout 30 "$qs" -p "$rt/cfg/shell.qml" 2>&1 | grep -oE "PROBE.*|WARN.*|ERROR.*|TypeError.*|ReferenceError.*" || true)
    local miss=""
    for want in "$@"; do
        [[ $out == *"$want"* ]] || miss="$miss $want"
    done
    if [ -z "$out" ] || [ -n "$miss" ]; then
        echo "FAIL $name:${miss:- no PROBE line}"
        echo "  $out"
        fail=1
    else
        echo "ok   $name"
    fi
}
breeze=("scheme=desktop" "mode=dark" "surface=#141618" "surfaceContainer=#202326" "surfaceContainerHigh=#292c30"
    "surfaceContainerHighest=#3e4144" "onSurface=#fcfcfc" "onSurfaceVariant=#cfd3d7" "outline=#a1a9b1"
    "primary=#3daee9" "onPrimary=#fcfcfc" "primaryContainer=#204457" "error=#da4453" "errorContainer=#462227"
    "tertiary=#9b59b6" "yellow=#f67400" "green=#27ae60")
probe "KDE scheme (DC1)" "$rt/none" KDE auto "${breeze[@]}"
probe "portal accent (DC3)" "$rt/none" GNOME auto "scheme=desktop" "surface=#24273a" "primary=#3daee9" \
    "primaryContainer=#2c506f" "onPrimary=#181926" "error=#ed8796"
CFG="$rt/plain" probe "KDE, kdeglobals without colours: the portal" "$rt/none" "Hyprland:KDE" auto \
    "primary=#3daee9" "surface=#24273a"
probe "Spectra's theme.json wins" "$rt/spectra" KDE auto "scheme=spectra-test" "surface=#102030" "primary=#ff8800" \
    "surfaceContainer=#1e2030"
probe "source=desktop over Spectra" "$rt/spectra" KDE desktop "${breeze[@]}"
probe "source=spectra: no desktop" "$rt/none" KDE spectra "scheme=catppuccin-macchiato" "surface=#24273a" "primary=#8aadf4"
probe "source=builtin" "$rt/spectra" KDE builtin "scheme=catppuccin-macchiato" "surface=#24273a" "primary=#8aadf4"
exit $fail
