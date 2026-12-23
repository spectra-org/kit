# One app's home-manager module: programs.spectra.<name>.{enable,package,settings,extraSettings},
# its package, its config file and (with advanced.services.manage) its user unit. Works without the shell's module.
{
    name,
    file,
    what,
    package,
    # The generated options of its config file.
    options,
    example ? ''{ refresh_min = 30; }'',
    # The package takes the shell's Quickshell (music, vault).
    quickshell ? false,
    # cfg -> appUnit's arguments (./unit.nix); null: no unit.
    unit ? null,
    # cfg -> the command that checks the file (the path comes last), run by the app's own
    # package: for apps the shell does not know (mail, contacts). null: the shell's
    # `spectra config check` when the shell is installed.
    check ? null,
}: {
    config,
    lib,
    pkgs,
    ...
}: let
    top = config.programs.spectra;
    cfg = top.${name};
    s = import ./settings.nix {inherit config lib pkgs;};
    u = import ./unit.nix {inherit config lib;};
    v = s.values cfg;
    f =
        if check == null
        then s.render name v
        else s.renderWith (check cfg) name v;
in {
    imports = [../home/common.nix];

    options.programs.spectra.${name} = {
        enable = lib.mkEnableOption what;
        package = lib.mkOption {
            type = lib.types.package;
            default = pkgs.callPackage package (lib.optionalAttrs quickshell {quickshell = top.advanced.quickshell;});
            defaultText = lib.literalExpression "pkgs.callPackage <spectra>/apps/${name}/nix/package.nix { }";
            description = "The spectra-${name} package.";
        };
        settings = s.settingsOption options file example;
        extraSettings = s.extraOption file;
    };

    config = lib.mkMerge [
        {warnings = s.storeWarnings "${name}.settings" v;}
        (lib.mkIf cfg.enable {
            home.packages = [cfg.package];
            xdg.configFile."spectra/${file}" = lib.mkIf (f != null) {source = f;};
        })
        (lib.mkIf (cfg.enable && top.advanced.services.manage && unit != null) {
            systemd.user.services."spectra-${name}" = u.appUnit (unit cfg);
        })
    ];
}
