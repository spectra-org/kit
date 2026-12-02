//! Secrets for modules that log in somewhere (calendar, music, home):
//! a `password_file`, else a `password_command`, else the
//! keyring (Secret Service, attributes `service = "spectra"`,
//! `account = <key>`). Never logged, never sent anywhere but where the
//! module sends it.
//!
//! Prompts: reading, storing over or deleting never asks the
//! user. A locked keyring (an autologin before the lock screen's PAM run
//! unlocked it) is `SecretError::Locked`; a service waits with
//! `wait_unlocked` (watches the collection, no prompt) and goes on by
//! itself. Only a new sign-in may show the keyring's unlock prompt:
//! `store_new`.

use std::collections::HashMap;
use std::fmt;

use spectra_rt::BoxFuture;

mod fake;
mod keyring;
mod password;

pub use fake::FakeStore;
pub use keyring::Keyring;
pub use keyring::wake::wake;
pub use password::{PasswordError, from_command, from_file, resolve};

pub const SERVICE: &str = "spectra";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecretError {
    /// No Secret Service on the session bus (no gnome-keyring, KWallet...).
    Unavailable,
    /// The keyring is locked (nobody unlocked it yet, or the unlock prompt
    /// of a sign-in was dismissed).
    Locked,
    Failed,
}

impl fmt::Display for SecretError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unavailable => "no keyring (Secret Service) found",
            Self::Locked => "the keyring is locked",
            Self::Failed => "the keyring failed",
        })
    }
}

/// The keyring, behind a trait so tests never touch a real one. `key` is
/// the `account` attribute. `get`, `set` and `delete` never prompt.
pub trait SecretStore: Send + Sync {
    fn get<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<Option<String>, SecretError>>;
    fn set<'a>(&'a self, key: &'a str, secret: &'a str) -> BoxFuture<'a, Result<(), SecretError>>;
    /// True when there was one.
    fn delete<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<bool, SecretError>>;

    /// Asks the user to unlock (the Secret Service's prompt). Only for a
    /// new sign-in: use `store_new`, never on a read.
    fn unlock(&self) -> BoxFuture<'_, Result<(), SecretError>> {
        Box::pin(async { Ok(()) })
    }

    /// Resolves once the keyring is unlocked (at once when it is). Never
    /// prompts; watches the collection's `Locked` property.
    fn wait_unlocked(&self) -> BoxFuture<'_, ()> {
        Box::pin(async {})
    }
}

/// Stores the secret of a new sign-in: the only path that may show
/// the unlock prompt, and only when the keyring is locked.
pub async fn store_new(
    store: &(impl SecretStore + ?Sized),
    key: &str,
    secret: &str,
) -> Result<(), SecretError> {
    match store.set(key, secret).await {
        Err(SecretError::Locked) => {
            store.unlock().await?;
            store.set(key, secret).await
        }
        r => r,
    }
}

fn attributes(key: &str) -> HashMap<&str, &str> {
    HashMap::from([("service", SERVICE), ("account", key)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[spectra_rt::test]
    async fn only_a_new_sign_in_prompts() {
        let s = FakeStore::locked();
        assert_eq!(s.set("k", "v").await, Err(SecretError::Locked));
        assert_eq!(s.prompts(), 0);
        store_new(&s, "k", "v").await.unwrap();
        assert_eq!(s.prompts(), 1);
        assert_eq!(s.get("k").await.unwrap().as_deref(), Some("v"));
        // Unlocked: no prompt at all.
        store_new(&s, "k2", "w").await.unwrap();
        assert_eq!(s.prompts(), 1);
    }

    #[spectra_rt::test]
    async fn wait_unlocked_ends_when_unlocked() {
        use std::sync::Arc;
        use std::time::Duration;
        let s = Arc::new(FakeStore::locked());
        let w = spectra_rt::spawn({
            let s = s.clone();
            async move { s.wait_unlocked().await }
        });
        spectra_rt::time::sleep(Duration::from_millis(50)).await;
        assert!(!w.is_finished());
        s.unlock_now();
        spectra_rt::time::timeout(Duration::from_secs(1), w)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(s.prompts(), 0);
    }
}
