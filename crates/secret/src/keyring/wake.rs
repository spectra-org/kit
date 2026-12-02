//! Wakes the Secret Service before a lock screen's PAM run: a ping to its
//! bus name, which D-Bus activates when no daemon runs (one crashed, or
//! none started yet). pam_gnome_keyring only unlocks a running daemon;
//! with none it stashes the password for a session phase a lock screen
//! never runs, and the login keyring stays locked. gnome-keyring listens on
//! its control socket before it takes the bus name, so an answer means PAM
//! can reach it.

use std::time::Duration;

use super::DEST;

/// True once the Secret Service answered within `timeout`; false when
/// there is none (no session bus, nothing activatable) or it was too slow.
pub async fn wake(timeout: Duration) -> bool {
    match zbus::Connection::session().await {
        Ok(c) => wake_on(&c, timeout).await,
        Err(_) => false,
    }
}

pub async fn wake_on(c: &zbus::Connection, timeout: Duration) -> bool {
    let ping = c.call_method(
        Some(DEST),
        "/org/freedesktop/secrets",
        Some("org.freedesktop.DBus.Peer"),
        "Ping",
        &(),
    );
    matches!(spectra_rt::time::timeout(timeout, ping).await, Ok(Ok(_)))
}
