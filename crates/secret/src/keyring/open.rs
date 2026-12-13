//! One bus connection and one Secret Service session per `Keyring`, made
//! on first use and kept. gnome-keyring registers a client from a queued
//! callback while the client's first call may already be handled: a new
//! connection per call (each a new client) and a new session per call made
//! it abort in OpenSession. Calls at once wait for the first to open them.
//! After a failure both are dropped and made anew (the daemon restarted).

use std::sync::Arc;

use oo7::dbus::Service;
use spectra_rt::sync::Mutex;

use crate::SecretError;

pub(super) enum Bus {
    Session,
    /// A bus by address (tests: a private bus).
    #[cfg(test)]
    Address(String),
    /// A connection given by the caller (tests: peer to peer); kept.
    Given(zbus::Connection),
}

#[derive(Default)]
struct Open {
    connection: Option<zbus::Connection>,
    service: Option<Arc<Service>>,
}

pub(super) struct Opened {
    bus: Bus,
    open: Mutex<Open>,
}

impl Opened {
    pub(super) fn new(bus: Bus) -> Self {
        Self {
            bus,
            open: Mutex::new(Open::default()),
        }
    }

    pub(super) async fn connection(&self) -> Result<zbus::Connection, SecretError> {
        let mut o = self.open.lock().await;
        self.connect(&mut o).await
    }

    async fn connect(&self, o: &mut Open) -> Result<zbus::Connection, SecretError> {
        let addr: Option<&str> = match &self.bus {
            Bus::Given(c) => return Ok(c.clone()),
            Bus::Session => None,
            #[cfg(test)]
            Bus::Address(a) => Some(a.as_str()),
        };
        if let Some(c) = &o.connection {
            return Ok(c.clone());
        }
        let c = match addr {
            None => zbus::Connection::session().await,
            Some(a) => zbus::connection::Builder::address(a).build().await,
        }
        .map_err(|_| SecretError::Unavailable)?;
        Ok(o.connection.insert(c).clone())
    }

    pub(super) async fn service(&self) -> Result<Arc<Service>, SecretError> {
        let mut o = self.open.lock().await;
        if let Some(s) = &o.service {
            return Ok(s.clone());
        }
        let c = self.connect(&mut o).await?;
        let s = Service::new_with_connection(&c)
            .await
            .map_err(|_| SecretError::Unavailable)?;
        Ok(o.service.insert(Arc::new(s)).clone())
    }

    /// Forgets the session and an own connection: the next call opens anew.
    pub(super) async fn reset(&self) {
        *self.open.lock().await = Open::default();
    }
}
