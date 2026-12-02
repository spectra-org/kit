//! In-memory keyring for tests (also the login and logout tests). It can
//! be locked like a keyring at an autologin: reads fail `Locked`,
//! `unlock` counts as a prompt the user answered, `unlock_now` is the
//! lock screen's PAM run.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use spectra_rt::BoxFuture;
use spectra_rt::sync::watch;

use crate::{SecretError, SecretStore};

pub struct FakeStore {
    pub items: Mutex<HashMap<String, String>>,
    pub fail: Option<SecretError>,
    /// True while locked; `lock_now`, `unlock_now`.
    pub locked: watch::Sender<bool>,
    /// Unlock prompts shown (`prompts()`).
    pub prompts: AtomicUsize,
}

impl Default for FakeStore {
    fn default() -> Self {
        Self {
            items: Mutex::default(),
            fail: None,
            locked: watch::channel(false).0,
            prompts: AtomicUsize::new(0),
        }
    }
}

impl FakeStore {
    /// A keyring that starts locked.
    pub fn locked() -> Self {
        let s = Self::default();
        s.locked.send_replace(true);
        s
    }

    /// Unlocked from outside, without a prompt (the lock screen's PAM run).
    pub fn unlock_now(&self) {
        self.locked.send_replace(false);
    }

    pub fn lock_now(&self) {
        self.locked.send_replace(true);
    }

    /// How many unlock prompts were shown.
    pub fn prompts(&self) -> usize {
        self.prompts.load(Ordering::SeqCst)
    }

    fn check(&self) -> Result<(), SecretError> {
        if let Some(e) = self.fail {
            return Err(e);
        }
        if *self.locked.borrow() {
            return Err(SecretError::Locked);
        }
        Ok(())
    }
}

impl SecretStore for FakeStore {
    fn get<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<Option<String>, SecretError>> {
        Box::pin(async move {
            self.check()?;
            Ok(self.items.lock().unwrap().get(key).cloned())
        })
    }

    fn set<'a>(&'a self, key: &'a str, secret: &'a str) -> BoxFuture<'a, Result<(), SecretError>> {
        Box::pin(async move {
            self.check()?;
            self.items.lock().unwrap().insert(key.into(), secret.into());
            Ok(())
        })
    }

    fn delete<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<bool, SecretError>> {
        Box::pin(async move {
            self.check()?;
            Ok(self.items.lock().unwrap().remove(key).is_some())
        })
    }

    fn unlock(&self) -> BoxFuture<'_, Result<(), SecretError>> {
        Box::pin(async move {
            if let Some(e) = self.fail {
                return Err(e);
            }
            if *self.locked.borrow() {
                self.prompts.fetch_add(1, Ordering::SeqCst);
                self.locked.send_replace(false);
            }
            Ok(())
        })
    }

    fn wait_unlocked(&self) -> BoxFuture<'_, ()> {
        let mut rx = self.locked.subscribe();
        Box::pin(async move {
            let _ = rx.wait_for(|l| !*l).await;
        })
    }
}
