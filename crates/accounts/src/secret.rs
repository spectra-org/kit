//! An account's secrets: only in the keyring (`<app>/<name>`, more
//! of one account as `<app>/<name>/<part>`: `proxy`, `refresh`, …), or,
//! for a config account, where the config points (`password_file`,
//! `password_command`: sops-nix, agenix). Never in a file of the app's,
//! never logged.

use std::path::Path;
use std::sync::Arc;

pub use spectra_secret::{PasswordError, SecretError, SecretStore};

use crate::model::{Account, Login};
use crate::shared::{Shared, SharedFile};

/// The keyring key of an account's main secret: `<app>/<name>`.
pub fn key(app: &str, name: &str) -> String {
    format!("{app}/{name}")
}

/// The keyring key of one more secret of an account: `<app>/<name>/<part>`.
pub fn part_key(app: &str, name: &str, part: &str) -> String {
    format!("{app}/{name}/{part}")
}

/// Where one secret of an account comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretRef {
    pub file: Option<std::path::PathBuf>,
    pub command: Option<String>,
    /// The keyring key, used when neither is set.
    pub key: String,
}

impl SecretRef {
    /// From an account's fields: `<prefix>_file` / `<prefix>_command`
    /// (`password`, `token`, `api_key`, `proxy_password`), else the keyring
    /// under `part` (`None`: the main key).
    pub fn of(app: &str, a: &Account, prefix: &str, part: Option<&str>) -> Self {
        Self {
            file: a.str(&format!("{prefix}_file")).map(Into::into),
            command: a.str(&format!("{prefix}_command")).map(Into::into),
            key: match part {
                Some(p) => part_key(app, &a.name, p),
                None => key(app, &a.name),
            },
        }
    }

    /// The config (or the adopted copy) points to a file or a command: the
    /// app can't sign it in or out.
    pub fn external(&self) -> bool {
        self.file.is_some() || self.command.is_some()
    }

    /// The secret: the file, else the command, else the keyring.
    pub async fn resolve(&self, store: &Arc<dyn SecretStore>) -> Result<String, PasswordError> {
        spectra_secret::resolve(
            self.file.as_deref().map(Path::new),
            self.command.as_deref(),
            &self.key,
            store,
        )
        .await
    }

    /// Whether it can sign in without asking: a file or a command counts as
    /// there (read when used); else the keyring entry decides. A keyring
    /// that fails is an error, never "Sign in needed".
    pub async fn login(&self, store: &Arc<dyn SecretStore>) -> Result<Login, SecretError> {
        if self.external() {
            return Ok(Login::Ok);
        }
        Ok(match store.get(&self.key).await? {
            Some(s) if !s.is_empty() => Login::Ok,
            _ => Login::Needed,
        })
    }
}

impl Shared {
    /// Where its secret comes from: the config's file or command, else the
    /// keyring at [`Shared::secret`].
    pub fn secret_ref(&self) -> SecretRef {
        SecretRef {
            file: self.password_file.clone(),
            command: self.password_command.clone(),
            key: if self.secret.is_empty() {
                crate::shared::keyring_key(&self.name)
            } else {
                self.secret.clone()
            },
        }
    }
}

/// An account's main secret: the shared account's when it uses one
/// ([`Account::shared`]), else its own ([`SecretRef::of`] with `prefix`).
/// `None`: the shared account it names is gone (show "Sign in needed").
pub fn account_ref(app: &str, a: &Account, prefix: &str, shared: &SharedFile) -> Option<SecretRef> {
    match a.shared() {
        Some(n) => shared.find(n).map(Shared::secret_ref),
        None => Some(SecretRef::of(app, a, prefix, None)),
    }
}

/// [`SecretRef::login`] for [`account_ref`]: a shared account gone is
/// `Needed`.
pub async fn account_login(
    app: &str,
    a: &Account,
    prefix: &str,
    shared: &SharedFile,
    store: &Arc<dyn SecretStore>,
) -> Result<Login, SecretError> {
    match account_ref(app, a, prefix, shared) {
        Some(r) => r.login(store).await,
        None => Ok(Login::Needed),
    }
}

/// Stores a signed-in account's secrets: `(part, secret)`, `None` the main
/// key.
pub async fn store_all(
    store: &Arc<dyn SecretStore>,
    app: &str,
    name: &str,
    secrets: &[(Option<String>, String)],
) -> Result<(), SecretError> {
    for (part, s) in secrets {
        let k = match part {
            Some(p) => part_key(app, name, p),
            None => key(app, name),
        };
        spectra_secret::store_new(store.as_ref(), &k, s).await?;
    }
    Ok(())
}

/// Sign out: removes the main key and the given parts. True when any was
/// there.
pub async fn sign_out(
    store: &Arc<dyn SecretStore>,
    app: &str,
    name: &str,
    parts: &[&str],
) -> Result<bool, SecretError> {
    let mut any = store.delete(&key(app, name)).await?;
    for p in parts {
        any |= store.delete(&part_key(app, name, p)).await?;
    }
    Ok(any)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Fields, Source};
    use crate::shared::{Shared, SharedFile};
    use spectra_secret::FakeStore;

    fn account(fields: serde_json::Value) -> Account {
        Account {
            name: "home".into(),
            kind: "subsonic".into(),
            fields: fields.as_object().cloned().unwrap_or_else(Fields::new),
            source: Source::Config,
            locked: vec![],
            adopted: false,
            prefs: Fields::new(),
        }
    }

    fn fake(items: &[(&str, &str)]) -> Arc<dyn SecretStore> {
        let s = FakeStore::default();
        for (k, v) in items {
            s.items.lock().unwrap().insert((*k).into(), (*v).into());
        }
        Arc::new(s)
    }

    #[spectra_rt::test]
    async fn a_fresh_config_account_needs_a_sign_in() {
        let a = account(serde_json::json!({"url": "https://x"}));
        let r = SecretRef::of("music", &a, "password", None);
        assert_eq!(r.key, "music/home");
        assert_eq!(r.login(&fake(&[])).await, Ok(Login::Needed));
        assert_eq!(r.login(&fake(&[("music/home", "pw")])).await, Ok(Login::Ok));
        assert_eq!(
            r.login(&fake(&[("music/home", "")])).await,
            Ok(Login::Needed)
        );
    }

    #[spectra_rt::test]
    async fn a_file_or_command_works_with_no_prompt() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("pw");
        std::fs::write(&f, "from-sops\n").unwrap();
        let a = account(serde_json::json!({"password_file": f}));
        let r = SecretRef::of("music", &a, "password", None);
        assert!(r.external());
        assert_eq!(r.login(&fake(&[])).await, Ok(Login::Ok));
        assert_eq!(r.resolve(&fake(&[])).await.unwrap(), "from-sops");

        let a = account(serde_json::json!({"token_command": "printf agenix"}));
        let r = SecretRef::of("home", &a, "token", None);
        assert_eq!(r.resolve(&fake(&[])).await.unwrap(), "agenix");
        assert_eq!(r.login(&fake(&[])).await, Ok(Login::Ok));
    }

    #[spectra_rt::test]
    async fn a_failing_keyring_is_an_error_not_sign_in_needed() {
        let a = account(serde_json::json!({}));
        let r = SecretRef::of("calendar", &a, "password", None);
        let broken: Arc<dyn SecretStore> = Arc::new(FakeStore {
            fail: Some(SecretError::Locked),
            ..Default::default()
        });
        assert_eq!(r.login(&broken).await, Err(SecretError::Locked));
    }

    fn shared_file() -> SharedFile {
        let mut f = SharedFile::default();
        f.put(Shared::new(
            "nextcloud",
            "nextcloud",
            "https://c.example",
            "alice",
        ))
        .unwrap();
        f
    }

    #[spectra_rt::test]
    async fn an_account_using_a_shared_one_takes_its_secret() {
        let mut a = account(serde_json::json!({"shared": "nextcloud"}));
        a.source = Source::App;
        let r = account_ref("calendar", &a, "password", &shared_file()).unwrap();
        assert_eq!(r.key, "spectra/nextcloud");
        let s = fake(&[("spectra/nextcloud", "app-pw"), ("calendar/home", "own")]);
        assert_eq!(r.resolve(&s).await.unwrap(), "app-pw");
        // Its own login otherwise.
        let own = account(serde_json::json!({}));
        let r = account_ref("calendar", &own, "password", &shared_file()).unwrap();
        assert_eq!(r.key, "calendar/home");
        // The shared account gone: none, the app shows "Sign in needed".
        assert_eq!(
            account_ref("calendar", &a, "password", &SharedFile::default()),
            None
        );
        assert_eq!(
            account_login("calendar", &a, "password", &SharedFile::default(), &s).await,
            Ok(Login::Needed)
        );
        assert_eq!(
            account_login("calendar", &a, "password", &shared_file(), &s).await,
            Ok(Login::Ok)
        );
    }

    #[spectra_rt::test]
    async fn a_config_shared_account_reads_its_file() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("pw");
        std::fs::write(&f, "from-sops\n").unwrap();
        let mut sh = Shared::new("nextcloud", "nextcloud", "https://c.example", "alice");
        sh.password_file = Some(f);
        let r = sh.secret_ref();
        assert!(r.external());
        assert_eq!(r.resolve(&fake(&[])).await.unwrap(), "from-sops");
    }

    #[spectra_rt::test]
    async fn store_and_sign_out_parts() {
        let s = fake(&[]);
        store_all(
            &s,
            "music",
            "books",
            &[
                (None, "access".into()),
                (Some("refresh".into()), "r".into()),
            ],
        )
        .await
        .unwrap();
        assert_eq!(
            s.get("music/books/refresh").await.unwrap().as_deref(),
            Some("r")
        );
        assert!(
            sign_out(&s, "music", "books", &["refresh", "proxy"])
                .await
                .unwrap()
        );
        assert_eq!(s.get("music/books").await.unwrap(), None);
        assert!(!sign_out(&s, "music", "books", &["refresh"]).await.unwrap());
    }
}
