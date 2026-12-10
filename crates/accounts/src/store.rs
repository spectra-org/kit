//! The app's accounts file, `<state>/<app>/accounts.json`: the
//! accounts added in the app (their fields, never secrets) and what the app
//! changed about any account. The shape is music's own accounts overlay,
//! made general, so music's existing file reads and writes unchanged:
//!
//! ```json
//! {"version": 1,
//!  "accounts": {"home": {"enabled": false}},
//!  "added": [{"name": "books", "kind": "audiobookshelf", "url": "https://…"}],
//!  "adopted": true}
//! ```
//!
//! Written whole to a temp file renamed over the old one (0600); [`Watch`]
//! sees changes made by another process (the app's CLI, a second service).

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::model::{Fields, SHARED};

mod watch;
pub use watch::Watch;

/// The file's name in `<state>/<app>`.
pub const FILE: &str = "accounts.json";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    pub version: u32,
    /// What the app changed, by account name (an app's own keys).
    pub accounts: BTreeMap<String, Fields>,
    /// The accounts the app owns, in the order they were added.
    pub added: Vec<Stored>,
    /// The config's accounts were adopted; never again.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub adopted: bool,
    /// Accounts lost before adoption were looked for in earlier copies of
    /// the config; never again.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub restored: bool,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            version: 1,
            accounts: BTreeMap::new(),
            added: Vec::new(),
            adopted: false,
            restored: false,
        }
    }
}

/// One account the app owns: name, kind and the kind's fields.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stored {
    pub name: String,
    pub kind: String,
    /// Copied from the config once.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub adopted: bool,
    #[serde(flatten)]
    pub fields: Fields,
}

/// 1-64 letters, digits, `.`, `_` or `-` (a keyring key and a file name
/// part; the apps' rule).
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

impl Stored {
    /// An app account that uses the shared account `shared` (its login,
    /// server and user) and keeps no login of its own.
    pub fn using_shared(name: &str, kind: &str, shared: &str) -> Self {
        let mut fields = Fields::new();
        fields.insert(SHARED.into(), shared.into());
        Self {
            name: name.into(),
            kind: kind.into(),
            adopted: false,
            fields,
        }
    }

    /// The shared account it uses, if any.
    pub fn shared(&self) -> Option<&str> {
        self.fields.get(SHARED).and_then(serde_json::Value::as_str)
    }
}

impl Store {
    pub fn find(&self, name: &str) -> Option<&Stored> {
        self.added.iter().find(|a| a.name == name)
    }

    /// Adds an account the app owns: `bad_name`, or `taken` when the file
    /// has one of that name (the caller checks the config's).
    pub fn add(&mut self, a: Stored) -> Result<(), &'static str> {
        if !valid_name(&a.name) {
            return Err("bad_name");
        }
        if self.find(&a.name).is_some() {
            return Err("taken");
        }
        self.added.push(a);
        Ok(())
    }

    /// Replaces an owned account's fields (a sign-in that learned more).
    pub fn update(&mut self, name: &str, fields: Fields) -> bool {
        match self.added.iter_mut().find(|a| a.name == name) {
            Some(a) => {
                a.fields.extend(fields);
                true
            }
            None => false,
        }
    }

    /// Removes an owned account and its changes; false if there was none.
    pub fn remove(&mut self, name: &str) -> bool {
        let n = self.added.len();
        self.added.retain(|a| a.name != name);
        self.accounts.remove(name);
        self.added.len() != n
    }

    /// One account's changes, to edit.
    pub fn prefs_mut(&mut self, name: &str) -> &mut Fields {
        self.accounts.entry(name.to_string()).or_default()
    }

    /// Drops one account's changes.
    pub fn reset(&mut self, name: &str) {
        self.accounts.remove(name);
    }

    /// Drops change entries left empty.
    pub fn tidy(&mut self) {
        self.accounts.retain(|_, p| !p.is_empty());
    }
}

/// Reads the file; missing: an empty store. Unreadable or broken: an
/// error (the caller logs it and goes on with an empty store, never
/// overwriting the file until something changes).
pub fn read(path: &Path) -> Result<Store, String> {
    match std::fs::read_to_string(path) {
        Ok(t) => serde_json::from_str(&t).map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Store::default()),
        Err(e) => Err(e.to_string()),
    }
}

/// [`read`], logging a broken file once with `app`'s prefix.
pub fn load(path: &Path, app: &str) -> Store {
    read(path).unwrap_or_else(|e| {
        eprintln!("{app}: {}: {e}; ignored", path.display());
        Store::default()
    })
}

/// Writes the file whole: a temp file (0600) renamed over the old one.
pub fn save(path: &Path, store: &Store) -> std::io::Result<()> {
    write_json(path, store)
}

/// Writes any state file the same way: pretty JSON in a temp file (0600)
/// renamed over the old one.
pub(crate) fn write_json<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let text = serde_json::to_string_pretty(value).map_err(std::io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&tmp)?;
    f.write_all(text.as_bytes())?;
    f.sync_all()?;
    std::fs::rename(&tmp, path)
}

/// Reads, changes and writes the file in one go; returns `f`'s result.
pub fn edit<R>(path: &Path, f: impl FnOnce(&mut Store) -> R) -> std::io::Result<R> {
    let mut s = read(path).map_err(std::io::Error::other)?;
    let r = f(&mut s);
    s.tidy();
    save(path, &s)?;
    Ok(r)
}

#[cfg(test)]
mod tests;
