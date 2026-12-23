# lib/app.nix on stand-ins: with `check`, the app's own binary validates its file (the shell's
# checker, which fails here, is not asked); without it, the shell's `spectra config check`.
# A derivation: building it is the test.
{pkgs}: let
    inherit (pkgs) lib;
    t = lib.types;
    any = lib.mkOption {
        type = t.attrsOf t.anything;
        default = {};
    };
    options = pkgs.writeText "options.nix" ''
        { lib, o }: { n = o.opt { type = lib.types.int; }; }
    '';
    # Passes on a file with `n = 1`, fails on anything else.
    appPkg = pkgs.writeShellScriptBin "spectra-demo" ''
        [ "$1 $2" = "config check" ] && grep -q '^n = 1$' "$3"
    '';
    shellPkg = pkgs.writeShellScriptBin "spectra" ''
        echo "$@" >> $TMPDIR/shell-called
        [ "$3" = --file ] && [ "$4" = shell-app ] || exit 1
    '';
    mkApp = name: extra:
        import ../modules/lib/app.nix ({
                inherit name options;
                file = "${name}.toml";
                what = name;
                package = null;
            }
            // extra);
    eval = n: settings:
        (lib.evalModules {
            modules = [
                {
                    options = {
                        home.packages = lib.mkOption {
                            type = t.listOf t.anything;
                            default = [];
                        };
                        home.sessionVariables = any;
                        xdg.configFile = any;
                        systemd.user.services = any;
                        systemd.user.sessionVariables = any;
                        warnings = lib.mkOption {
                            type = t.listOf t.anything;
                            default = [];
                        };
                        programs.spectra.shell.enable = lib.mkOption {default = true;};
                        programs.spectra.shell.package = lib.mkOption {default = shellPkg;};
                    };
                }
                (mkApp "demo" {check = cfg: "${cfg.package}/bin/spectra-demo config check";})
                (mkApp "shell-app" {})
                {_module.args.pkgs = pkgs;}
                {
                    programs.spectra.demo = {
                        enable = true;
                        package = appPkg;
                    };
                    programs.spectra.shell-app = {
                        enable = true;
                        package = appPkg;
                    };
                }
                {programs.spectra.${n}.settings = settings;}
            ];
        }).config.xdg.configFile."spectra/${n}.toml".source;
    own = eval "demo" {n = 1;};
    viaShell = eval "shell-app" {n = 1;};
    # Built on its own: must fail (the app's checker refuses n = 2).
    refused = eval "demo" {n = 2;};
in
    pkgs.runCommand "app-settings-check" {failed = pkgs.testers.testBuildFailure refused;} ''
        grep -q '^n = 1$' ${own} ${viaShell}
        touch $out
    ''
