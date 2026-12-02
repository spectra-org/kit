/// One app's names: everything else is derived from them.
#[derive(Clone, Copy, Debug)]
pub struct App {
    /// `home`: the config table, the state dir, the socket suffix, log prefix.
    pub name: &'static str,
    /// `spectra-home`: the binary.
    pub bin: &'static str,
    /// `SPECTRA_HOME`: overrides where the binary is.
    pub bin_env: &'static str,
    /// `SPECTRA_HOME_CONFIG`: an app config file anywhere.
    pub config_env: &'static str,
    /// `spectra-home.service`: the systemd user unit the home-manager module makes.
    pub unit: &'static str,
}

#[cfg(test)]
pub(crate) const TEST: App = App {
    name: "home",
    bin: "spectra-home",
    bin_env: "SPECTRA_HOME",
    config_env: "SPECTRA_HOME_CONFIG",
    unit: "spectra-home.service",
};
