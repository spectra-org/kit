# Helpers for the generated options and for turning their values into TOML.
# `null` (unset) leaves Spectra's own default; only what is set reaches the file.
{lib}: let
    t = lib.types;
    show = v: lib.generators.toPretty {multiline = false;} v;
in rec {
    # An optional setting. `rust` is Spectra's default (docs only).
    opt = {
        type,
        description ? null,
        rust ? null,
    }:
        lib.mkOption ({
                type = t.nullOr type;
                default = null;
                defaultText =
                    if rust == null
                    then lib.literalMD "`null` (unset)"
                    else lib.literalMD "`null` (unset: Spectra's default, `${show rust}`)";
            }
            // lib.optionalAttrs (description != null) {inherit description;});

    # A setting the file must have when its table is there (an account's url).
    req = {
        type,
        description ? null,
    }:
        lib.mkOption ({inherit type;} // lib.optionalAttrs (description != null) {inherit description;});

    # The options of one generated file.
    load = file:
        import file {
            inherit lib;
            o = {inherit opt req;};
        };

    # A submodule of a generated file's options (for `settings`).
    settingsType = file: t.submodule {options = load file;};

    # Values without the unset (null) ones, recursively (also in lists of tables).
    clean = v:
        if lib.isAttrs v && !(lib.isDerivation v)
        then lib.mapAttrs (_: clean) (lib.filterAttrs (_: x: x != null) v)
        else if lib.isList v
        then map clean (lib.filter (x: x != null) v)
        else v;
}
