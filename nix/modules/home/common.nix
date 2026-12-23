# What the shell's and the apps' home-manager modules share (programs.spectra.advanced); each imports it.
{
    config,
    lib,
    pkgs,
    ...
}: let
    top = config.programs.spectra;
    on = n: top.${n}.enable or false;
in {
    # One instance however many copies import it (the apps bring their own from the kit).
    key = "spectra/home/common";
    options.programs.spectra.advanced = {
        quickshell = lib.mkOption {
            type = lib.types.package;
            default = pkgs.quickshell;
            defaultText = lib.literalExpression "pkgs.quickshell";
            description = "Quickshell package used to run the shell. Keep it from the same nixpkgs as the system (EGL).";
        };

        checkConfig = lib.mkOption {
            type = lib.types.bool;
            default = true;
            description = ''
                Check every written file while building (`spectra config check` of the shell, or
                the standalone app's own `config check`)
                (ranges, URLs, names: what the types alone do not catch), so a bad
                value fails `home-manager switch` instead of the session. The shell's apps
                are checked when the shell is installed (`shell.enable`).
            '';
        };

        services.manage = lib.mkOption {
            type = lib.types.bool;
            default = true;
            description = ''
                Run each enabled app's service (music, calendar, home, vault) as its
                own systemd user unit (`spectra-music`, `spectra-calendar`,
                `spectra-home`, `spectra-vault`) instead of a detached process the
                daemon or the app spawns. Sets SPECTRA_SERVICES=systemd for the units and the session;
                `spectra-org/shell/tools/dev` overrides it. A switch to a new package restarts a
                running unit; the music unit is reloaded instead (`spectra-music
                handover`: the new build takes over and plays on), as is
                `spectra-music restart`.
            '';
        };
    };

    config = lib.mkIf (top.advanced.services.manage && ((top.shell.enable or false) || lib.any on ["music" "calendar" "home" "vault"])) {
        systemd.user.sessionVariables.SPECTRA_SERVICES = "systemd";
        home.sessionVariables.SPECTRA_SERVICES = "systemd";
    };
}
