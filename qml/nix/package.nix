# spectra-qml-kit: the shared QML kit as files (shaders built, fonts copied); the shell and the apps take theirs from here.
{
    lib,
    stdenvNoCC,
    qt6,
    callPackage,
    writeShellScript,
}:
stdenvNoCC.mkDerivation (finalAttrs: {
    pname = "spectra-qml-kit";
    version = "0.1.0";

    src = lib.fileset.toSource {
        root = ./..;
        fileset = lib.fileset.unions [../core ../designs ../modules];
    };

    nativeBuildInputs = [qt6.qtshadertools];
    # qtshadertools (qsb, build time only) pulls in qtbase; this is not a Qt app.
    dontWrapQtApps = true;

    dontConfigure = true;
    dontBuild = true;
    installPhase = ''
        runHook preInstall
        cp -r . $out
        # Shaders: rebuilt from their .frag, so the shipped .qsb never drifts.
        find $out -name '*.frag' -exec sh -c 'qsb --glsl "100 es,120,150" --hlsl 50 --msl 12 -o "$1.qsb" "$1"' _ {} \;
        mkdir -p $out/assets/fonts
        cp -L ${callPackage ./fonts.nix {}}/*.ttf $out/assets/fonts/
        runHook postInstall
    '';

    passthru.installIcon = callPackage ./icon.nix {};

    # `linkIn <dir>`: every link under <dir> into qml (the dev tree's way to share the
    # kit) becomes a writable copy of the same path from this package. A user's tree keeps
    # the kit's layout (qml/<path> ↔ <tree>/<path>), so imports resolve unchanged.
    passthru.linkIn = writeShellScript "spectra-qml-kit-link-in" ''
        set -eu
        # Listed first: the loop replaces links with folders find would walk into.
        for l in $(find "$1" -type l); do
            t=$(readlink "$l")
            case "$t" in
            */kit/qml/*) rel=''${t##*/kit/qml/} ;;
            *) continue ;;
            esac
            rm "$l"
            cp -rL --no-preserve=mode ${finalAttrs.finalPackage}/"$rel" "$l"
        done
        # A tree without the links (a repo of its own, 145) lists them in links.txt
        # in the working directory: `<path> kit qml/<path in the kit>`.
        [ -f links.txt ] || exit 0
        while read -r p repo t; do
            [ "$repo" = kit ] || continue
            case "$p" in "$1" | "$1"/*) ;; *) continue ;; esac
            rm -rf "$p"
            mkdir -p "$(dirname "$p")"
            cp -rL --no-preserve=mode ${finalAttrs.finalPackage}/"''${t#qml/}" "$p"
        done <links.txt
    '';

    meta = {
        description = "Spectra's QML kit: Theme, Look, blocks, motion, the app window and accounts pages, fonts";
        license = lib.licenses.gpl3Only;
    };
})
