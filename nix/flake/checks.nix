{inputs, ...}: {
    # clippy and the tests in the sandbox, every package builds (`nix flake
    # check` alone only evaluates them), and the kit's tree checks on this repo
    # (qmldir, scroll views, sizes, imports, cross-repo pins; tools/arch-allow.txt).
    # This repo's own checks: the other files here.
    perSystem = {
        config,
        inputs',
        lib,
        pkgs,
        ...
    }: let
        lint =
            if inputs ? kit
            then inputs'.kit.packages.spectra-lint
            else config.packages.spectra-lint;
    in {
        checks =
            {
                workspace-clippy = config.packages.spectra-workspace.clippy;
                workspace-tests = config.packages.spectra-workspace.tests;
                lint = pkgs.runCommand "spectra-lint-check" {} ''
                    ${lint}/bin/spectra-lint ${../..}
                    touch $out
                '';
                # lib/app.nix: an app's own checker (mail, contacts) vs the shell's.
                app-settings = import ../tests/app-settings.nix {inherit pkgs;};
                # installIcon: the template where theming looks (under
                # share/icons, which every profile links), the packaged icon in
                # the default colours, an unknown slot refused.
                install-icon = let
                    install = config.packages.spectra-qml-kit.installIcon;
                in
                    pkgs.runCommand "install-icon-check" {} ''
                        printf '<svg fill="{{icon-ink}}" stroke="{{icon-tile}}"/>\n' >t.svg
                        ${install} t.svg spectra-x p
                        cmp t.svg p/share/icons/spectra-templates/spectra-x.svg
                        grep -q 'fill="#8aadf4" stroke="#24273a"' p/share/icons/hicolor/scalable/apps/spectra-x.svg
                        test ! -e p/share/icons/spectra-templates/index.theme
                        printf '<svg fill="{{icon-nope}}"/>\n' >bad.svg
                        if ${install} bad.svg spectra-y q 2>/dev/null; then
                          echo "installIcon took an unknown slot" >&2
                          exit 1
                        fi
                        touch $out
                    '';
            }
            // lib.mapAttrs' (n: lib.nameValuePair "package-${n}") config.packages;
    };
}
