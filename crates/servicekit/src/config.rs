//! Which file an app's config comes from, first match wins:
//! 1. `<config_env>` (an `<name>.toml` anywhere),
//! 2. `~/.config/spectra/<name>.toml` (`$XDG_CONFIG_HOME/spectra`) when it exists,
//! 3. the `[<name>]` table of Spectra's config.toml (`SPECTRA_CONFIG`, else
//!    `~/.config/spectra/config.toml`),
//! 4. the defaults.
//!
//! An app's own file holds the table's keys at its top level, and there
//! `enable` defaults to true (the file is there to use the app); in
//! config.toml it stays false until set.

use std::path::{Path, PathBuf};

use anyhow::{Context, anyhow};
use serde::de::DeserializeOwned;

use crate::App;
use crate::env::{Env, set};
use crate::paths;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// The app's own file.
    App(PathBuf),
    /// The app's table in Spectra's config.toml.
    Spectra(PathBuf),
    /// No file: the defaults.
    Default,
}

impl Source {
    /// The file to watch for changes.
    pub fn path(&self) -> Option<&Path> {
        match self {
            Source::App(p) | Source::Spectra(p) => Some(p),
            Source::Default => None,
        }
    }
}

/// An app's config as the loader needs it.
pub trait AppConfig: DeserializeOwned + Default {
    /// Records whether `enable` was in the file.
    fn set_enable_set(&mut self, set: bool);
    fn validate(&self) -> anyhow::Result<()>;
}

impl App {
    /// The source by the rules above (looks at the disk).
    pub fn config_source(&self, env: Env) -> Source {
        if let Some(p) = set(env, self.config_env) {
            return Source::App(p.into());
        }
        if let Some(p) = paths::config_dir(env).map(|d| d.join(format!("{}.toml", self.name)))
            && p.exists()
        {
            return Source::App(p);
        }
        match paths::spectra_config(env) {
            Some(p) if p.exists() => Source::Spectra(p),
            _ => Source::Default,
        }
    }

    /// Reads and checks the config from `src`. An own file that is missing
    /// (only possible through `config_env`) gives the defaults with `enable = true`.
    pub fn load<C: AppConfig>(&self, src: &Source) -> anyhow::Result<C> {
        match src {
            Source::Default => Ok(C::default()),
            Source::App(p) => {
                let text = match std::fs::read_to_string(p) {
                    Ok(t) => t,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
                    Err(e) => return Err(e).with_context(|| format!("reading {}", p.display())),
                };
                self.parse_own(&text)
                    .with_context(|| format!("in {}", p.display()))
            }
            Source::Spectra(p) => {
                let text = std::fs::read_to_string(p)
                    .with_context(|| format!("reading {}", p.display()))?;
                self.parse_spectra(&text)
                    .with_context(|| format!("in {}", p.display()))
            }
        }
    }

    /// The app's own file's text.
    pub fn parse_own<C: AppConfig>(&self, text: &str) -> anyhow::Result<C> {
        let mut t: toml::Table = toml::from_str(text).map_err(|e| anyhow!("{e}"))?;
        t.entry("enable").or_insert(toml::Value::Boolean(true));
        let mut c: C = t.try_into().map_err(|e| anyhow!("{}: {e}", self.name))?;
        c.set_enable_set(true);
        c.validate()?;
        Ok(c)
    }

    /// Spectra's config.toml text: only the app's table counts here.
    pub fn parse_spectra<C: AppConfig>(&self, text: &str) -> anyhow::Result<C> {
        let mut t: toml::Table = toml::from_str(text).map_err(|e| anyhow!("{e}"))?;
        let c: C = match t.remove(self.name) {
            Some(m) => {
                let set = m.get("enable").is_some();
                let mut c: C = m.try_into().map_err(|e| anyhow!("{}: {e}", self.name))?;
                c.set_enable_set(set);
                c
            }
            None => C::default(),
        };
        c.validate()?;
        Ok(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::TEST as APP;
    use std::ffi::OsString;

    #[derive(Debug, Default, serde::Deserialize)]
    #[serde(default, deny_unknown_fields)]
    struct C {
        enable: bool,
        #[serde(skip)]
        enable_set: bool,
        area: Option<String>,
    }

    impl AppConfig for C {
        fn set_enable_set(&mut self, set: bool) {
            self.enable_set = set;
        }
        fn validate(&self) -> anyhow::Result<()> {
            match self.area.as_deref() {
                Some("") => Err(anyhow!("home: area is empty")),
                _ => Ok(()),
            }
        }
    }

    #[test]
    fn own_file_first_then_spectra_then_defaults() {
        let t = tempfile::tempdir().unwrap();
        let cfg = t.path().join("spectra");
        std::fs::create_dir_all(&cfg).unwrap();
        let home = t.path().to_owned();
        let env = move |k: &str| -> Option<OsString> {
            match k {
                "XDG_CONFIG_HOME" => Some(home.clone().into()),
                _ => None,
            }
        };
        assert_eq!(APP.config_source(&env), Source::Default);
        std::fs::write(cfg.join("config.toml"), "[home]\narea = \"office\"\n").unwrap();
        assert_eq!(
            APP.config_source(&env),
            Source::Spectra(cfg.join("config.toml"))
        );
        let c: C = APP.load(&APP.config_source(&env)).unwrap();
        assert!(!c.enable && !c.enable_set);
        assert_eq!(c.area.as_deref(), Some("office"));
        std::fs::write(cfg.join("home.toml"), "area = \"desk\"\n").unwrap();
        assert_eq!(APP.config_source(&env), Source::App(cfg.join("home.toml")));
        let c: C = APP.load(&APP.config_source(&env)).unwrap();
        assert!(
            c.enable && c.enable_set,
            "enable defaults to true in home.toml"
        );
        assert_eq!(c.area.as_deref(), Some("desk"));
        let explicit = t.path().join("elsewhere.toml");
        let home2 = t.path().to_owned();
        let env2 = move |k: &str| -> Option<OsString> {
            match k {
                "SPECTRA_HOME_CONFIG" => Some(explicit.clone().into()),
                "XDG_CONFIG_HOME" => Some(home2.clone().into()),
                _ => None,
            }
        };
        let src = APP.config_source(&env2);
        assert_eq!(src, Source::App(t.path().join("elsewhere.toml")));
        let c: C = APP.load(&src).unwrap();
        assert!(c.enable, "a missing own file: defaults, on");
    }

    #[test]
    fn errors_name_the_app() {
        assert!(
            APP.parse_own::<C>("enable = false\n")
                .is_ok_and(|c| !c.enable)
        );
        let e = format!("{:#}", APP.parse_own::<C>("nope = 1\n").unwrap_err());
        assert!(e.starts_with("home: "), "{e}");
        let e = format!("{:#}", APP.parse_own::<C>("area = \"\"\n").unwrap_err());
        assert!(e.contains("area is empty"), "{e}");
        let c: C = APP.parse_spectra("[bar]\nx = 1\n").unwrap();
        assert!(!c.enable && !c.enable_set);
    }
}
