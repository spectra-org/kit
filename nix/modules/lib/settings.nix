# The typed settings of a config file: its options, its TOML, the store-secret warnings.
{
    config,
    lib,
    pkgs,
}: let
    top = config.programs.spectra;
    o = import ../../options/lib.nix {inherit lib;};
    toml = pkgs.formats.toml {};
in rec {
    # The file's TOML: typed settings, raw extraSettings on top.
    values = c: lib.recursiveUpdate (o.clean c.settings) c.extraSettings;

    # null when empty. checker: the command that validates the file (it gets the path
    # last), or null for none; checkConfig = false turns it off.
    renderWith = checker: name: v: let
        raw = toml.generate "spectra-${name}.toml" v;
    in
        if v == {}
        then null
        else if top.advanced.checkConfig && checker != null
        then
            pkgs.runCommand "spectra-${name}.toml" {} ''
                HOME=$TMPDIR ${checker} ${raw} >/dev/null
                cp ${raw} $out
            ''
        else raw;

    # The shell's own files and its apps': `spectra config check` when the shell is
    # installed. A standalone app (mail, contacts) gives renderWith its own checker.
    render = name: v:
        renderWith (
            if top.shell.enable or false
            then "${top.shell.package}/bin/spectra config check --file ${name}"
            else null
        )
        name
        v;

    # `*_file` settings that point into the world-readable store.
    storeSecrets = path: v:
        if lib.isAttrs v
        then
            lib.concatLists (lib.mapAttrsToList (k: x:
                if lib.hasSuffix "_file" k && lib.isString x && lib.hasPrefix builtins.storeDir x
                then ["${path}.${k}"]
                else storeSecrets "${path}.${k}" x)
            v)
        else if lib.isList v
        then lib.concatLists (lib.imap0 (i: x: storeSecrets "${path}.${toString i}" x) v)
        else [];

    storeWarnings = path: v: map (p: "programs.spectra.${p} points into the Nix store, which every user can read; use a secret manager's path (sops-nix, agenix) instead.") (storeSecrets path v);

    # options: the generated options file of this config file (spectra-org/shell/nix/options/generated<name>.nix).
    settingsOption = options: file: example:
        lib.mkOption {
            type = o.settingsType options;
            default = {};
            example = lib.literalExpression example;
            description = ''
                Written to ~/.config/spectra/${file}. Typed: every key of the file,
                generated from Spectra's config types (see the options below). Unset
                keys keep Spectra's default and are left out of the file; when
                nothing is set, no file is written. Secrets: give `*_file` a path
                outside the store (sops-nix `config.sops.secrets.<x>.path`, agenix
                `config.age.secrets.<x>.path`) or use `*_command`.
            '';
        };

    extraOption = file:
        lib.mkOption {
            type = toml.type;
            default = {};
            example = lib.literalExpression ''{ some_new_key = true; }'';
            description = ''
                Raw TOML merged over `settings` into ${file}, unchecked by the types:
                for keys a newer Spectra knows and these options do not yet.
            '';
        };
}
