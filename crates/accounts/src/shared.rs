//! The shared accounts file, `<state>/spectra/accounts.json`: accounts
//! several apps can use instead of each signing in on its own (a
//! Nextcloud account Calendar, Files and the sync use). Server, user,
//! display name and where the secret is (a keyring key, or a config's
//! `password_file`/`password_command`); never a secret.
//!
//! ```json
//! {"version": 1,
//!  "accounts": [{"name": "nextcloud", "kind": "nextcloud",
//!                "url": "https://cloud.example.org", "user": "alice",
//!                "display_name": "Alice Example",
//!                "secret": "spectra/nextcloud"}]}
//! ```
//!
//! Every app reads it ([`read`], watched with [`Watch`]); only the app that
//! owns the kind and a sign-in the user let the other apps use write it
//! ([`edit`]). A config may declare a shared account as 106's managed ones
//! ([`SharedFile::declare`], run by the owning app at start): locked, and the
//! app can't remove it. An app's own account refers to one by name
//! ([`crate::Stored::using_shared`]) and keeps no login of its own. A file
//! of a newer `version` is refused, never misread or overwritten.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::model::{Declared, Fields};
use crate::store::{self, valid_name};

pub use crate::store::Watch;

/// The file's name in `<state>/spectra`.
pub const FILE: &str = "accounts.json";
/// The version this kit reads and writes.
pub const VERSION: u32 = 1;
/// The keyring prefix of shared secrets: `spectra/<name>`.
pub const KEYRING_APP: &str = "spectra";

/// `<state_home>/spectra/accounts.json` (`state_home`: `$XDG_STATE_HOME`).
pub fn path(state_home: &Path) -> PathBuf {
    state_home.join("spectra").join(FILE)
}

/// The shared file beside an app's state dir (`<state>/spectra/<app>`).
pub fn beside(app_state_dir: &Path) -> PathBuf {
    app_state_dir.parent().unwrap_or(app_state_dir).join(FILE)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SharedFile {
    pub version: u32,
    pub accounts: Vec<Shared>,
}

impl Default for SharedFile {
    fn default() -> Self {
        Self {
            version: VERSION,
            accounts: Vec::new(),
        }
    }
}

/// One shared account.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Shared {
    pub name: String,
    pub kind: String,
    /// The server's base address.
    #[serde(alias = "server")]
    pub url: String,
    #[serde(alias = "username")]
    pub user: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub display_name: String,
    /// The keyring key of its secret (`spectra/<name>`), used when the config
    /// gives no file or command.
    #[serde(default)]
    pub secret: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password_file: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password_command: Option<String>,
    /// The config file that declares it ("nextcloud.toml"); empty: added in
    /// an app.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub managed_by: String,
    /// The fields the config sets (read-only).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locked: Vec<String>,
    /// A kind's own keys, kept as they are.
    #[serde(flatten)]
    pub extra: Fields,
}

impl Shared {
    /// One added in an app, its secret in the keyring at `spectra/<name>`.
    pub fn new(name: &str, kind: &str, url: &str, user: &str) -> Self {
        Self {
            name: name.into(),
            kind: kind.into(),
            url: url.trim().trim_end_matches('/').into(),
            user: user.into(),
            secret: keyring_key(name),
            ..Default::default()
        }
    }

    /// Declared in a config (shown with a lock).
    pub fn managed(&self) -> bool {
        !self.managed_by.is_empty()
    }

    pub fn is_locked(&self, field: &str) -> bool {
        self.locked.iter().any(|f| f == field)
    }

    /// The config points to a file or a command: no sign-in in an app.
    pub fn external(&self) -> bool {
        self.password_file.is_some() || self.password_command.is_some()
    }
}

/// The keyring key of a shared account's secret.
pub fn keyring_key(name: &str) -> String {
    format!("{KEYRING_APP}/{name}")
}

impl SharedFile {
    pub fn find(&self, name: &str) -> Option<&Shared> {
        self.accounts.iter().find(|a| a.name == name)
    }

    pub fn find_mut(&mut self, name: &str) -> Option<&mut Shared> {
        self.accounts.iter_mut().find(|a| a.name == name)
    }

    /// The first account of a kind (what "Use your Nextcloud account" offers).
    pub fn first(&self, kind: &str) -> Option<&Shared> {
        self.accounts.iter().find(|a| a.kind == kind)
    }

    /// `kind`, else `kind-2`, `kind-3`, …: a name not taken yet.
    pub fn free_name(&self, kind: &str) -> String {
        if self.find(kind).is_none() {
            return kind.into();
        }
        (2..)
            .map(|n| format!("{kind}-{n}"))
            .find(|n| self.find(n).is_none())
            .unwrap_or_default()
    }

    /// Adds `a`, or replaces the one of its name (a sign-in again). A config
    /// one keeps its locked fields, its secret's place and its lock.
    pub fn put(&mut self, mut a: Shared) -> Result<(), &'static str> {
        if !valid_name(&a.name) {
            return Err("bad_name");
        }
        if a.secret.is_empty() {
            a.secret = keyring_key(&a.name);
        }
        let Some(old) = self.find_mut(&a.name) else {
            self.accounts.push(a);
            return Ok(());
        };
        if !old.managed() {
            *old = a;
            return Ok(());
        }
        if !old.is_locked("user") {
            old.user = a.user;
        }
        if !old.is_locked("url") {
            old.url = a.url;
        }
        if !old.is_locked("display_name") && !a.display_name.is_empty() {
            old.display_name = a.display_name;
        }
        for (k, v) in a.extra {
            if !old.is_locked(&k) {
                old.extra.insert(k, v);
            }
        }
        Ok(())
    }

    /// Removes an account added in an app; `in_config` for a declared one.
    pub fn remove(&mut self, name: &str) -> Result<bool, &'static str> {
        match self.find(name) {
            Some(a) if a.managed() => Err("in_config"),
            Some(_) => {
                self.accounts.retain(|a| a.name != name);
                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// The config's shared accounts (`managed_by`: its file's name) into the
    /// file: added or updated with their fields locked, and the ones the
    /// config dropped removed (their keyring entry stays until signed out).
    /// True when the file changed.
    pub fn declare(&mut self, declared: &[Declared], managed_by: &str) -> bool {
        let before = self.accounts.clone();
        self.accounts
            .retain(|a| a.managed_by != managed_by || declared.iter().any(|d| d.name == a.name));
        for d in declared {
            let Some(mut a) = from_declared(d) else {
                eprintln!(
                    "accounts: shared account {:?} in {managed_by} is not valid; left out",
                    d.name
                );
                continue;
            };
            a.managed_by = managed_by.into();
            match self.find_mut(&d.name) {
                Some(old) => {
                    // What the app learned stays where the config is silent.
                    if !a.is_locked("display_name") && a.display_name.is_empty() {
                        a.display_name = std::mem::take(&mut old.display_name);
                    }
                    *old = a;
                }
                None => self.accounts.push(a),
            }
        }
        self.accounts != before
    }
}

fn from_declared(d: &Declared) -> Option<Shared> {
    let mut m = d.fields.clone();
    m.insert("name".into(), Value::String(d.name.clone()));
    m.insert("kind".into(), Value::String(d.kind.clone()));
    let locked = d
        .fields
        .keys()
        .map(|k| match k.as_str() {
            "server" => "url".to_string(),
            "username" => "user".to_string(),
            k => k.to_string(),
        })
        .collect();
    let mut a: Shared = serde_json::from_value(Value::Object(m)).ok()?;
    if !valid_name(&a.name) {
        return None;
    }
    a.url = a.url.trim().trim_end_matches('/').into();
    if a.secret.is_empty() {
        a.secret = keyring_key(&a.name);
    }
    a.locked = locked;
    Some(a)
}

/// Reads the file; missing: empty. Broken, unreadable or of a newer
/// version: an error (the caller goes on without shared accounts).
pub fn read(path: &Path) -> Result<SharedFile, String> {
    let f: SharedFile = match std::fs::read_to_string(path) {
        Ok(t) => serde_json::from_str(&t).map_err(|e| e.to_string())?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(SharedFile::default()),
        Err(e) => return Err(e.to_string()),
    };
    if f.version > VERSION {
        return Err(format!(
            "version {} is newer than this app reads ({VERSION})",
            f.version
        ));
    }
    Ok(f)
}

/// [`read`], logging a problem once with `app`'s prefix.
pub fn load(path: &Path, app: &str) -> SharedFile {
    read(path).unwrap_or_else(|e| {
        eprintln!("{app}: {}: {e}; no shared accounts", path.display());
        SharedFile::default()
    })
}

/// Reads, changes and writes the file in one go (0600, renamed over the
/// old one); a file it can't read is left alone.
pub fn edit<R>(path: &Path, f: impl FnOnce(&mut SharedFile) -> R) -> std::io::Result<R> {
    let mut s = read(path).map_err(std::io::Error::other)?;
    let r = f(&mut s);
    s.version = VERSION;
    store::write_json(path, &s)?;
    Ok(r)
}

/// Which of `apps` have an account using the shared `name`
/// (`<state_home>/spectra/<app>/accounts.json`), for "Used by" and the
/// sign-out's warning.
pub fn used_by(state_home: &Path, name: &str, apps: &[&str]) -> Vec<String> {
    apps.iter()
        .filter(|app| {
            let p = state_home.join("spectra").join(app).join(store::FILE);
            store::read(&p).is_ok_and(|s| s.added.iter().any(|a| a.shared() == Some(name)))
        })
        .map(|a| a.to_string())
        .collect()
}

#[cfg(test)]
mod tests;
