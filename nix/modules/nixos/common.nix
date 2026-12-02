# programs.spectra.users: who gets the system pieces that are per user (i2c, the passkey helper); the parts that use it import it.
{lib, ...}: {
    # One instance however many copies import it.
    key = "spectra/nixos/common";
    options.programs.spectra.users = lib.mkOption {
        type = lib.types.listOf lib.types.str;
        default = [];
        example = ["me"];
        description = ''
            The users Spectra's system pieces are for: added to the i2c group
            (`brightness`, for /dev/i2c-*) and to the passkey helper's group, so
            each gets one virtual FIDO key (`vault.passkeys`). Set as the groups'
            `members`, so the list may be derived from `config.users.users`
            without infinite recursion.'';
    };
}
