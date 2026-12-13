//! The keyring on a private bus (a `dbus-daemon` of its own, with no
//! service files, so nothing real is ever activated): a Secret Service
//! that starts late or restarts (gnome-keyring crashed and was activated
//! anew) is followed by its NameOwnerChanged, not the 5 s retry or the
//! 30 s recheck. Skipped when no `dbus-daemon` is on PATH (the Nix check
//! sandbox); the dev shell has one.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

use super::Keyring;
use super::fake_service::{start_on_bus, unlock_from_outside};
use super::wake::wake_on;
use crate::SecretStore;

struct PrivateBus {
    child: Child,
    address: String,
    _dir: tempfile::TempDir,
}

impl Drop for PrivateBus {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn private_bus() -> Option<PrivateBus> {
    let dir = tempfile::tempdir().unwrap();
    let conf = dir.path().join("bus.conf");
    let config = format!(
        "<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN\" \
         \"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\">\
         <busconfig><type>session</type><listen>unix:dir={}</listen>\
         <auth>EXTERNAL</auth><policy context=\"default\">\
         <allow send_destination=\"*\"/><allow receive_sender=\"*\"/><allow own=\"*\"/></policy></busconfig>",
        dir.path().display()
    );
    std::fs::write(&conf, config).unwrap();
    let mut child = Command::new("dbus-daemon")
        .arg(format!("--config-file={}", conf.display()))
        .args(["--nofork", "--print-address=1"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut line = String::new();
    BufReader::new(child.stdout.take()?)
        .read_line(&mut line)
        .ok()?;
    Some(PrivateBus {
        child,
        address: line.trim().to_owned(),
        _dir: dir,
    })
}

macro_rules! bus_or_skip {
    () => {
        match private_bus() {
            Some(b) => b,
            None => {
                eprintln!("no dbus-daemon on PATH: skipped");
                return;
            }
        }
    };
}

async fn client(bus: &PrivateBus) -> zbus::Connection {
    zbus::connection::Builder::address(bus.address.as_str())
        .build()
        .await
        .unwrap()
}

fn waiting(k: Arc<Keyring>) -> spectra_rt::JoinHandle<()> {
    spectra_rt::spawn(async move { k.wait_unlocked().await })
}

#[spectra_rt::test]
async fn a_late_secret_service_is_seen_at_once() {
    let bus = bus_or_skip!();
    let k = Arc::new(Keyring::with_connection(client(&bus).await, "test"));
    let w = waiting(k);
    spectra_rt::time::sleep(Duration::from_millis(300)).await;
    assert!(!w.is_finished(), "no Secret Service yet");
    let (_server, _state) = start_on_bus(&bus.address, false).await;
    spectra_rt::time::timeout(Duration::from_secs(2), w)
        .await
        .expect("seen by its NameOwnerChanged, not the 5 s retry")
        .unwrap();
}

#[spectra_rt::test]
async fn a_restarted_secret_service_is_followed() {
    let bus = bus_or_skip!();
    let (first, _) = start_on_bus(&bus.address, true).await;
    let k = Arc::new(Keyring::with_connection(client(&bus).await, "test"));
    let w = waiting(k);
    spectra_rt::time::sleep(Duration::from_millis(300)).await;
    // The daemon crashes; a new one is activated, still locked.
    drop(first);
    spectra_rt::time::sleep(Duration::from_millis(200)).await;
    let (second, _) = start_on_bus(&bus.address, true).await;
    spectra_rt::time::sleep(Duration::from_millis(300)).await;
    assert!(!w.is_finished(), "the new daemon is locked too");
    unlock_from_outside(&second).await;
    spectra_rt::time::timeout(Duration::from_secs(2), w)
        .await
        .expect("the new daemon's unlock seen within 2 s")
        .unwrap();
}

/// The session-bus keyring connects once: one client, one session (a new
/// client per call raced gnome-keyring's client table and aborted it).
#[spectra_rt::test]
async fn a_keyring_is_one_client_of_the_secret_service() {
    let bus = bus_or_skip!();
    let (_server, state) = start_on_bus(&bus.address, false).await;
    let k = Keyring::at_address(bus.address.clone(), "test");
    // The first calls at once (a sign-in stores, then reads at once).
    let (a, b) = spectra_rt::future::zip(k.get("music/a"), k.get("music/b")).await;
    assert_eq!((a, b), (Ok(None), Ok(None)));
    for _ in 0..3 {
        k.set("music/x", "s").await.unwrap();
        assert_eq!(k.get("music/x").await.unwrap().as_deref(), Some("s"));
    }
    let s = state.lock().unwrap();
    assert_eq!((s.sessions, s.callers.len()), (1, 1));
}

/// A restarted daemon does not know the old session: the next call opens
/// a new one instead of failing.
#[spectra_rt::test]
async fn a_restarted_secret_service_gets_a_new_session() {
    let bus = bus_or_skip!();
    let (first, _) = start_on_bus(&bus.address, false).await;
    let k = Keyring::at_address(bus.address.clone(), "test");
    k.set("music/x", "old").await.unwrap();
    drop(first);
    spectra_rt::time::sleep(Duration::from_millis(200)).await;
    let (_second, state) = start_on_bus(&bus.address, false).await;
    k.set("music/x", "new").await.unwrap();
    assert_eq!(k.get("music/x").await.unwrap().as_deref(), Some("new"));
    assert_eq!(state.lock().unwrap().sessions, 1);
}

#[spectra_rt::test]
async fn wake_answers_only_with_a_secret_service() {
    let bus = bus_or_skip!();
    let c = client(&bus).await;
    assert!(
        !wake_on(&c, Duration::from_secs(2)).await,
        "nothing to wake"
    );
    let (_server, _) = start_on_bus(&bus.address, true).await;
    assert!(wake_on(&c, Duration::from_secs(2)).await);
}
