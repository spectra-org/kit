# `installIcon <template> <name> <prefix>`: an app's icon, one source for both of
# its files. The template (an SVG with colour slots, `{{icon-ink}}`) goes to
# share/icons/spectra-templates/<name>.svg, where theming finds it and recolours
# it (under share/icons because every profile links that, share/spectra not; no
# index.theme, so icon lookup never sees it); the packaged icon is the template
# in the default colours (Catppuccin Macchiato; theming's `primary` style maps
# the same slots to the same colours).
{
    writeShellScript,
    gnused,
    gnugrep,
}:
writeShellScript "spectra-install-icon" ''
    set -eu
    src=$1 name=$2 prefix=$3
    install -Dm644 "$src" "$prefix/share/icons/spectra-templates/$name.svg"
    icon=$prefix/share/icons/hicolor/scalable/apps/$name.svg
    mkdir -p "$(dirname "$icon")"
    ${gnused}/bin/sed \
      -e 's/{{icon-tile}}/#24273a/g' \
      -e 's/{{icon-rim}}/#494d64/g' \
      -e 's/{{icon-muted}}/#494d64/g' \
      -e 's/{{icon-ink}}/#8aadf4/g' \
      -e 's/{{icon-accent}}/#c6a0f6/g' \
      -e 's/{{icon-warm}}/#eed49f/g' \
      "$src" >"$icon"
    if ${gnugrep}/bin/grep -q '{{' "$icon"; then
      echo "installIcon: $src names a slot that is not tile, rim, muted, ink, accent or warm" >&2
      exit 1
    fi
''
