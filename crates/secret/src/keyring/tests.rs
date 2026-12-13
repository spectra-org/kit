//! The keyring over a fake Secret Service: a locked login keyring is
//! never prompted for by a read, a write or a delete; `wait_unlocked` sees
//! the unlock within a second; a new sign-in (`store_new`) still prompts.

use std::sync::Arc;
use std::time::Duration;

use super::Keyring;
use super::fake_service::{seed, start, unlock_from_outside};
use crate::{SERVICE, SecretError, SecretStore, store_new};

const KEY: &str = "music/home";

async fn seeded(
    locked: bool,
) -> (
    zbus::Connection,
    Keyring,
    Arc<std::sync::Mutex<super::fake_service::State>>,
) {
    let (server, client, state) = start(locked).await;
    seed(
        &server,
        &state,
        &[("service", SERVICE), ("account", KEY)],
        "pw",
    )
    .await;
    (
        server,
        Keyring::with_connection(client, "Spectra test"),
        state,
    )
}

#[spectra_rt::test]
async fn reads_an_unlocked_keyring() {
    let (_server, k, state) = seeded(false).await;
    assert_eq!(k.get(KEY).await.unwrap().as_deref(), Some("pw"));
    assert_eq!(k.get("other").await.unwrap(), None);
    k.set("calendar/x", "s").await.unwrap();
    assert_eq!(k.get("calendar/x").await.unwrap().as_deref(), Some("s"));
    assert!(k.delete("calendar/x").await.unwrap());
    assert_eq!(k.get("calendar/x").await.unwrap(), None);
    assert_eq!(state.lock().unwrap().prompts, 0);
}

/// Every call opening its own session raced gnome-keyring's client table
/// (it aborted in OpenSession): one session for the keyring's lifetime.
#[spectra_rt::test]
async fn every_call_shares_one_session() {
    let (_server, k, state) = seeded(false).await;
    for _ in 0..3 {
        k.get(KEY).await.unwrap();
        k.set("calendar/x", "s").await.unwrap();
        k.delete("calendar/x").await.unwrap();
    }
    k.wait_unlocked().await;
    assert_eq!(state.lock().unwrap().sessions, 1);
}

#[spectra_rt::test]
async fn a_locked_keyring_is_never_prompted_for() {
    let (_server, k, state) = seeded(true).await;
    assert_eq!(k.get(KEY).await, Err(SecretError::Locked));
    assert_eq!(k.set(KEY, "new").await, Err(SecretError::Locked));
    assert_eq!(k.delete(KEY).await, Err(SecretError::Locked));
    let s = state.lock().unwrap();
    assert_eq!(s.prompts, 0, "no Prompt object was made");
    assert!(s.locked);
}

#[spectra_rt::test]
async fn wait_unlocked_sees_the_unlock_within_a_second() {
    let (server, k, state) = seeded(true).await;
    let k = Arc::new(k);
    let w = spectra_rt::spawn({
        let k = k.clone();
        async move { k.wait_unlocked().await }
    });
    spectra_rt::time::sleep(Duration::from_millis(200)).await;
    assert!(!w.is_finished(), "still locked");
    unlock_from_outside(&server).await;
    spectra_rt::time::timeout(Duration::from_secs(1), w)
        .await
        .expect("woke within 1 s")
        .unwrap();
    assert_eq!(k.get(KEY).await.unwrap().as_deref(), Some("pw"));
    assert_eq!(state.lock().unwrap().prompts, 0);
}

#[spectra_rt::test]
async fn wait_unlocked_returns_at_once_when_unlocked() {
    let (_server, k, _state) = seeded(false).await;
    spectra_rt::time::timeout(Duration::from_secs(1), k.wait_unlocked())
        .await
        .unwrap();
}

#[spectra_rt::test]
async fn a_new_sign_in_prompts() {
    let (_server, k, state) = seeded(true).await;
    store_new(&k, "home/x", "token").await.unwrap();
    assert_eq!(state.lock().unwrap().prompts, 1);
    assert_eq!(k.get("home/x").await.unwrap().as_deref(), Some("token"));
}

/// A real gnome-keyring, only under `tools/keyring-test/run.sh` (a private
/// bus, a throwaway keyring it locks and unlocks ~2 s into the wait the
/// way pam_gnome_keyring does). Never the session's keyring.
#[spectra_rt::test]
#[ignore = "needs tools/keyring-test/run.sh"]
async fn live_gnome_keyring_unlock_is_seen() {
    assert_eq!(
        std::env::var("SPECTRA_KEYRING_TEST").as_deref(),
        Ok("1"),
        "only under tools/keyring-test/run.sh"
    );
    let k = Keyring::session("Spectra test");
    assert_eq!(k.get(KEY).await, Err(SecretError::Locked));
    // The lock screen's PAM run, ~2 s into the wait: gnome-keyring's own
    // unlock with the password (no prompt), on a connection of its own.
    spectra_rt::spawn(async {
        spectra_rt::time::sleep(Duration::from_secs(2)).await;
        let c = zbus::Connection::session().await.unwrap();
        let svc = "org.freedesktop.secrets";
        let r = c
            .call_method(
                Some(svc),
                "/org/freedesktop/secrets",
                Some("org.freedesktop.Secret.Service"),
                "OpenSession",
                &("plain", zbus::Variant::from("")),
            )
            .await
            .unwrap();
        let (_, session): (zbus::OwnedVariant, zbus::OwnedObjectPath) =
            r.body().deserialize().unwrap();
        let col = zbus::ObjectPath::try_from("/org/freedesktop/secrets/collection/login").unwrap();
        let master = (session, Vec::<u8>::new(), b"kwtest".to_vec(), "text/plain");
        c.call_method(
            Some(svc),
            "/org/freedesktop/secrets",
            Some("org.gnome.keyring.InternalUnsupportedGuiltRiddenInterface"),
            "UnlockWithMasterPassword",
            &(col, master),
        )
        .await
        .unwrap();
    });
    let t = std::time::Instant::now();
    spectra_rt::time::timeout(Duration::from_secs(20), k.wait_unlocked())
        .await
        .expect("unlock seen");
    let took = t.elapsed();
    eprintln!("keyring-test: unlock seen after {took:?}");
    assert!(
        took < Duration::from_secs(5),
        "by a signal, not the recheck"
    );
    assert_eq!(k.get(KEY).await.unwrap().as_deref(), Some("pw"));
}
