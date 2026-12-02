//! The desktop keyring over D-Bus (oo7's Secret Service client): the
//! default collection (the `default` alias, the login keyring). Never
//! calls `Unlock` or `CreateCollection` except in `unlock`: both
//! show a prompt.

use std::time::Duration;

use oo7::dbus::{Collection, Service};
use spectra_rt::BoxFuture;
use spectra_rt::stream::StreamExt;
use zbus::{MatchRule, MessageStream};

use crate::{SecretError, SecretStore, attributes};

const DEST: &str = "org.freedesktop.secrets";
/// A check without a signal: some keyrings never say they unlocked.
const RECHECK: Duration = Duration::from_secs(30);
/// No Secret Service yet (not started at login): try again after this.
const RETRY: Duration = Duration::from_secs(5);

/// `connection`: a private bus in tests; `None` is the session bus.
/// `label`: what the keyring app shows before the key, e.g. "Spectra
/// calendar".
pub struct Keyring {
    connection: Option<zbus::Connection>,
    label: &'static str,
}

impl Keyring {
    pub fn session(label: &'static str) -> Self {
        Self {
            connection: None,
            label,
        }
    }

    pub fn with_connection(c: zbus::Connection, label: &'static str) -> Self {
        Self {
            connection: Some(c),
            label,
        }
    }

    async fn connect(&self) -> Result<zbus::Connection, SecretError> {
        match &self.connection {
            Some(c) => Ok(c.clone()),
            None => zbus::Connection::session()
                .await
                .map_err(|_| SecretError::Unavailable),
        }
    }

    async fn service(&self, c: &zbus::Connection) -> Result<Service, SecretError> {
        Service::new_with_connection(c)
            .await
            .map_err(|_| SecretError::Unavailable)
    }

    /// The default collection, never created here (that prompts).
    async fn collection(&self, c: &zbus::Connection) -> Result<Option<Collection>, SecretError> {
        self.service(c)
            .await?
            .with_alias("default")
            .await
            .map_err(|_| SecretError::Failed)
    }

    /// The default collection when it is there and unlocked; `Locked`
    /// otherwise, never a prompt.
    async fn open(&self) -> Result<Option<Collection>, SecretError> {
        let c = self.connect().await?;
        let Some(col) = self.collection(&c).await? else {
            return Ok(None);
        };
        if col.is_locked().await.map_err(|_| SecretError::Failed)? {
            return Err(SecretError::Locked);
        }
        Ok(Some(col))
    }

    async fn find(&self, key: &str) -> Result<Vec<oo7::dbus::Item>, SecretError> {
        let Some(col) = self.open().await? else {
            return Ok(Vec::new());
        };
        let items = col
            .search_items(&attributes(key))
            .await
            .map_err(|_| SecretError::Failed)?;
        for i in &items {
            if i.is_locked().await.map_err(|_| SecretError::Failed)? {
                return Err(SecretError::Locked);
            }
        }
        Ok(items)
    }

    /// Once the collection says `Locked` is false. Signals: its
    /// PropertiesChanged and the service's CollectionChanged; a recheck
    /// every 30 s for keyrings that send neither. A Secret Service that is
    /// gone or restarted (gnome-keyring can crash and be D-Bus activated
    /// anew): start over as soon as its name has a new owner.
    async fn wait(&self) {
        loop {
            match self.watch_once().await {
                Ok(true) => return,
                Ok(false) => {}
                Err(_) => self.until_owner_changes().await,
            }
        }
    }

    /// No answer from the Secret Service: until its name gets an owner,
    /// at most `RETRY` (a peer-to-peer connection has no bus to ask).
    async fn until_owner_changes(&self) {
        let Ok(c) = self.connect().await else {
            return spectra_rt::time::sleep(RETRY).await;
        };
        // Subscribed first, then asked: no new owner slips through.
        let Ok(mut owners) = owner_changes(&c).await else {
            return spectra_rt::time::sleep(RETRY).await;
        };
        let owned = match zbus::fdo::DBusProxy::new(&c).await {
            Ok(p) => match zbus::names::BusName::try_from(DEST) {
                Ok(n) => p.name_has_owner(n).await.unwrap_or(true),
                Err(_) => true,
            },
            Err(_) => true,
        };
        if owned {
            // There but failing: no storm of retries.
            return spectra_rt::time::sleep(RETRY).await;
        }
        let _ = spectra_rt::time::timeout(RETRY, owners.next()).await;
    }

    /// True when unlocked (or nothing to wait for); false to start over.
    async fn watch_once(&self) -> Result<bool, SecretError> {
        let c = self.connect().await?;
        // Before the first call: a restart from here on is seen.
        let owners = owner_changes(&c).await?;
        let Some(col) = self.collection(&c).await? else {
            return Ok(true);
        };
        let path = col.path().to_owned();
        let signal = || {
            MatchRule::builder()
                .msg_type(zbus::message::Type::Signal)
                .sender(DEST)
        };
        let props = signal()
            .interface("org.freedesktop.DBus.Properties")
            .member("PropertiesChanged")
            .path(path)
            .build()
            .map_err(|_| SecretError::Failed)?;
        let changed = signal()
            .interface("org.freedesktop.Secret.Service")
            .member("CollectionChanged")
            .build()
            .map_err(|_| SecretError::Failed)?;
        let queue = std::num::NonZeroUsize::new(16);
        let a = MessageStream::for_match_rule(props, &c, queue)
            .await
            .map_err(|_| SecretError::Failed)?;
        let b = MessageStream::for_match_rule(changed, &c, queue)
            .await
            .map_err(|_| SecretError::Failed)?;
        let mut signals = a.or(b).map(Some).or(owners.map(|_| None));
        loop {
            // Subscribed first, then checked: no unlock slips through.
            if !col.is_locked().await.map_err(|_| SecretError::Failed)? {
                return Ok(true);
            }
            // A signal or the recheck: look again. A new owner (a restart)
            // or the stream ended: anew, with a fresh session.
            if let Ok(None | Some(None)) = spectra_rt::time::timeout(RECHECK, signals.next()).await
            {
                return Ok(false);
            }
        }
    }
}

/// NameOwnerChanged of the Secret Service's bus name.
async fn owner_changes(c: &zbus::Connection) -> Result<MessageStream, SecretError> {
    let rule = MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender("org.freedesktop.DBus")
        .interface("org.freedesktop.DBus")
        .member("NameOwnerChanged")
        .arg(0, DEST)
        .build()
        .map_err(|_| SecretError::Failed)?;
    MessageStream::for_match_rule(rule, c, std::num::NonZeroUsize::new(4))
        .await
        .map_err(|_| SecretError::Failed)
}

impl SecretStore for Keyring {
    fn get<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<Option<String>, SecretError>> {
        Box::pin(async move {
            let items = self.find(key).await?;
            let Some(item) = items.first() else {
                return Ok(None);
            };
            let s = item.secret().await.map_err(|_| SecretError::Failed)?;
            Ok(Some(String::from_utf8_lossy(s.as_bytes()).to_string()))
        })
    }

    fn set<'a>(&'a self, key: &'a str, secret: &'a str) -> BoxFuture<'a, Result<(), SecretError>> {
        Box::pin(async move {
            // No default collection yet: making one prompts (`unlock`).
            let col = self.open().await?.ok_or(SecretError::Locked)?;
            let label = format!("{}: {key}", self.label);
            col.create_item(&label, &attributes(key), secret, true, None)
                .await
                .map(|_| ())
                .map_err(|_| SecretError::Failed)
        })
    }

    fn delete<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Result<bool, SecretError>> {
        Box::pin(async move {
            let items = self.find(key).await?;
            for item in &items {
                item.delete(None).await.map_err(|_| SecretError::Failed)?;
            }
            Ok(!items.is_empty())
        })
    }

    fn unlock(&self) -> BoxFuture<'_, Result<(), SecretError>> {
        Box::pin(async move {
            let c = self.connect().await?;
            let col = self
                .service(&c)
                .await?
                .default_collection()
                .await
                .map_err(|_| SecretError::Locked)?;
            if col.is_locked().await.map_err(|_| SecretError::Failed)? {
                col.unlock(None).await.map_err(|_| SecretError::Locked)?;
            }
            Ok(())
        })
    }

    fn wait_unlocked(&self) -> BoxFuture<'_, ()> {
        Box::pin(self.wait())
    }
}

pub mod wake;

#[cfg(test)]
mod bus_tests;
#[cfg(test)]
mod fake_service;
#[cfg(test)]
mod tests;
