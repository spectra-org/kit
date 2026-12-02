# Wraps a package's programs and points its .desktop entries at the wrappers (gaming, the vault's autofill, theming's Electron loader).
{
    lib,
    runCommand,
    makeWrapper,
}: rec {
    # spectraDesktop <src> <dst> <prefix> <from> <to> [<from> <to>…]: copies a
    # .desktop entry, every <from> replaced by its <to>. DBusActivatable goes:
    # it would start the original past Exec. With <prefix>, an Exec of another
    # absolute path runs under it. A bare Exec finds the wrapper on PATH anyway.
    desktopScript = ''
        spectraDesktop() {
          local src=$1 dst=$2 prefix=$3 line orig i
          shift 3
          local -a pairs=("$@")
          while IFS= read -r line || [ -n "$line" ]; do
            case "$line" in DBusActivatable=*) continue ;; esac
            orig=$line
            for ((i = 0; i < ''${#pairs[@]}; i += 2)); do
              line=''${line//"''${pairs[i]}"/"''${pairs[i + 1]}"}
            done
            if [ -n "$prefix" ] && [ "$line" = "$orig" ]; then
              case "$line" in Exec=/*) line="Exec=$prefix ''${line#Exec=}" ;; esac
            fi
            printf '%s\n' "$line"
          done < "$src" > "$dst"
        }
    '';

    # `programs`: the names in bin/ to wrap (null: every executable there).
    # `wrapper`: shell that writes "$dst" for the program "$b", e.g. a makeWrapper call.
    # `prefix`: as spectraDesktop's.
    wrap = {
        pkg,
        suffix,
        wrapper,
        programs ? null,
        prefix ? "",
    }: let
        bins =
            if programs == null
            then "${pkg}/bin/*"
            else lib.concatMapStringsSep " " (p: "${pkg}/bin/${p}") programs;
        pairs =
            if programs == null
            then [["${pkg}/bin/" "$out/bin/"]]
            else map (p: ["${pkg}/bin/${p}" "$out/bin/${p}"]) programs;
        quoted = lib.concatMapStringsSep " " (p: ''"${lib.head p}" "${lib.last p}"'') pairs;
    in
        runCommand "${pkg.pname or pkg.name}-${suffix}"
        {nativeBuildInputs = [makeWrapper];}
        ''
            ${desktopScript}
            mkdir -p $out/bin $out/share/applications
            for b in ${bins}; do
              ${lib.optionalString (programs == null) ''[ -x "$b" ] || continue''}
              dst="$out/bin/$(basename "$b")"
              ${wrapper}
            done
            for f in ${pkg}/share/applications/*.desktop; do
              [ -e "$f" ] || continue
              spectraDesktop "$f" "$out/share/applications/$(basename "$f")" ${lib.escapeShellArg prefix} ${quoted}
            done
        '';
}
