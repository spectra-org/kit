# An app's systemd user unit (music, calendar, home, vault).
{
    config,
    lib,
}: let
    env = lib.optional config.programs.spectra.advanced.services.manage "SPECTRA_SERVICES=systemd";
in {
    # With `reload`, sd-switch reloads a unit whose package changed instead of
    # restarting it: music's new build takes over and plays on. `handover` exits
    # at once and the new service sends MAINPID only once systemd adopted it
    # (an "alien" main process is SIGKILLed on a stop; spectra-org/shell/nix/vm/music-switch.nix).
    appUnit = {
        description,
        exec,
        reload ? null,
        atLogin ? false,
    }:
        {
            Unit =
                {
                    Description = description;
                    After = ["graphical-session.target"];
                    PartOf = ["graphical-session.target"];
                }
                // lib.optionalAttrs (reload != null) {
                    X-SwitchMethod = "reload";
                };
            Service =
                {
                    Type = "exec";
                    ExecStart = exec;
                    Restart = "on-failure";
                    RestartSec = "5s";
                    Environment = env;
                }
                // lib.optionalAttrs (reload != null) {
                    ExecReload = reload;
                    NotifyAccess = "all";
                };
        }
        // lib.optionalAttrs atLogin {
            Install.WantedBy = ["graphical-session.target"];
        };
}
