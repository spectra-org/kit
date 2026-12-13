//! One bus connection and one Secret Service session per `Keyring`, made
//! on first use and kept. gnome-keyring registers a client from a queued
//! callback while the client's first call may already be handled: a new
//! connection per call (each a new client) and a new session per call made
//! it abort in OpenSession. After a failure both are dropped and made anew
//! (the daemon restarted, or the bus went away).

use std::sync::{Arc, Mutex};

use oo7::dbus::Service;

use crate::SecretError;

pub(super) enum Bus {
    Session,
    /// A bus by address (tests: a private bus).
    #[cfg(test)]
    Address(String),
    /// A connection given by the caller (tests: peer to peer); kept.
    Given(zbus::Connection),
}

pub(super) struct Opened {
    bus: Bus,
    connection: Mutex<Option<zbus::Connection>>,
    service: Mutex<Option<Arc<Service>>>,
}

impl Opened {
    pub(super) fn new(bus: Bus) -> Self {
        Self {
            bus,
            connection: Mutex::new(None),
            service: Mutex::new(None),
        }
    }

    pub(super) async fn connection(&self) -> Result<zbus::Connection, SecretError> {
        let addr: Option<&str> = match &self.bus {
            Bus::Given(c) => return Ok(c.clone()),
            Bus::Session => None,
            #[cfg(test)]
            Bus::Address(a) => Some(a.as_str()),
        };
        if let Some(c) = self.connection.lock().unwrap().clone() {
            return Ok(c);
        }
        let built = match addr {
            None => zbus::Connection::session().await,
            Some(a) => zbus::connection::Builder::address(a).build().await,
        };
        let c = built.map_err(|_| SecretError::Unavailable)?;
        // Two first calls at once: the first one stored wins.
        Ok(self.connection.lock().unwrap().get_or_insert(c).clone())
    }

    pub(super) async fn service(&self) -> Result<Arc<Service>, SecretError> {
        if let Some(s) = self.service.lock().unwrap().clone() {
            return Ok(s);
        }
        let c = self.connection().await?;
        let s = Service::new_with_connection(&c)
            .await
            .map_err(|_| SecretError::Unavailable)?;
        Ok(self
            .service
            .lock()
            .unwrap()
            .get_or_insert(Arc::new(s))
            .clone())
    }

    /// Forgets the session and an own connection: the next call opens anew.
    pub(super) fn reset(&self) {
        self.service.lock().unwrap().take();
        self.connection.lock().unwrap().take();
    }
}
