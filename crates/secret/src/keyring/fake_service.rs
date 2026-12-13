//! A fake Secret Service on a peer-to-peer D-Bus connection (tests):
//! one `login` collection behind the `default` alias, plain sessions only.
//! It counts the prompts it makes, so a test can prove a read never asked,
//! and the sessions it opens and for whom (a service is one client).

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use zbus::object_server::SignalEmitter;
use zbus::{Connection, ObjectServer, fdo, interface};
use zbus::{OwnedObjectPath, OwnedVariant as OwnedValue, Variant as Value};

pub const COLLECTION: &str = "/org/freedesktop/secrets/collection/login";

type Secret = (OwnedObjectPath, Vec<u8>, Vec<u8>, String);

#[derive(Default)]
pub struct State {
    pub locked: bool,
    /// Unlock prompts made (and answered: the fake user types the password).
    pub prompts: usize,
    /// Sessions opened, and the bus names that opened them (none on p2p).
    pub sessions: usize,
    pub callers: HashSet<String>,
    open: HashSet<OwnedObjectPath>,
    items: Vec<(u32, HashMap<String, String>, Vec<u8>)>,
    next: u32,
}

type Shared = Arc<Mutex<State>>;

fn path(p: String) -> OwnedObjectPath {
    OwnedObjectPath::try_from(p).unwrap()
}

fn root() -> OwnedObjectPath {
    path("/".into())
}

/// Starts the fake on a socket pair; the client end for `Keyring`.
pub async fn start(locked: bool) -> (Connection, Connection, Shared) {
    let state: Shared = Arc::new(Mutex::new(State {
        locked,
        ..Default::default()
    }));
    let (a, b) = std::os::unix::net::UnixStream::pair().unwrap();
    let server = zbus::connection::Builder::unix_stream(a)
        .server(zbus::Guid::generate())
        .p2p()
        .serve_at("/org/freedesktop/secrets", FakeService(state.clone()))
        .serve_at(COLLECTION, FakeCollection(state.clone()));
    let client = zbus::connection::Builder::unix_stream(b).p2p();
    let (server, client) = spectra_rt::future::try_zip(server.build(), client.build())
        .await
        .unwrap();
    (server, client, state)
}

/// The fake on a (private) bus under the Secret Service's name; dropping
/// the connection is the daemon going away.
pub async fn start_on_bus(address: &str, locked: bool) -> (Connection, Shared) {
    let state: Shared = Arc::new(Mutex::new(State {
        locked,
        ..Default::default()
    }));
    let server = zbus::connection::Builder::address(address)
        .name("org.freedesktop.secrets")
        .serve_at("/org/freedesktop/secrets", FakeService(state.clone()))
        .serve_at(COLLECTION, FakeCollection(state.clone()))
        .build()
        .await
        .unwrap();
    (server, state)
}

/// The lock screen's PAM run: unlocked from outside, no prompt.
pub async fn unlock_from_outside(server: &Connection) {
    let iface = server
        .object_server()
        .interface::<_, FakeCollection>(COLLECTION)
        .await
        .unwrap();
    iface.get().await.0.lock().unwrap().locked = false;
    announce(server.object_server()).await;
}

async fn announce(server: &ObjectServer) {
    let iface = server
        .interface::<_, FakeCollection>(COLLECTION)
        .await
        .unwrap();
    iface
        .get()
        .await
        .locked_changed(iface.signal_emitter())
        .await
        .unwrap();
}

pub struct FakeService(Shared);

#[interface(name = "org.freedesktop.Secret.Service")]
impl FakeService {
    /// Session paths are unique across fakes: a restarted daemon does not
    /// know the old one's.
    async fn open_session(
        &self,
        algorithm: &str,
        _input: OwnedValue,
        #[zbus(header)] header: zbus::message::Header<'_>,
        #[zbus(object_server)] server: &ObjectServer,
    ) -> fdo::Result<(OwnedValue, OwnedObjectPath)> {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
        if algorithm != "plain" {
            return Err(fdo::Error::NotSupported("plain only".into()));
        }
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let p = path(format!("/org/freedesktop/secrets/session/s{n}"));
        {
            let mut s = self.0.lock().unwrap();
            s.sessions += 1;
            s.open.insert(p.clone());
            if let Some(sender) = header.sender() {
                s.callers.insert(sender.to_string());
            }
        }
        server.at(p.clone(), FakeSession).await?;
        Ok((OwnedValue::from(0u32), p))
    }

    fn read_alias(&self, name: &str) -> OwnedObjectPath {
        if name == "default" {
            path(COLLECTION.into())
        } else {
            root()
        }
    }

    async fn unlock(
        &self,
        objects: Vec<OwnedObjectPath>,
        #[zbus(object_server)] server: &ObjectServer,
    ) -> (Vec<OwnedObjectPath>, OwnedObjectPath) {
        let n = {
            let mut s = self.0.lock().unwrap();
            if !s.locked {
                return (objects, root());
            }
            s.prompts += 1;
            s.prompts
        };
        let p = path(format!("/org/freedesktop/secrets/prompt/u{n}"));
        let prompt = FakePrompt {
            state: self.0.clone(),
            objects,
        };
        server.at(p.clone(), prompt).await.unwrap();
        (Vec::new(), p)
    }

    #[zbus(property)]
    fn collections(&self) -> Vec<OwnedObjectPath> {
        vec![path(COLLECTION.into())]
    }
}

pub struct FakeSession;

#[interface(name = "org.freedesktop.Secret.Session")]
impl FakeSession {
    fn close(&self) {}
}

pub struct FakePrompt {
    state: Shared,
    objects: Vec<OwnedObjectPath>,
}

#[interface(name = "org.freedesktop.Secret.Prompt")]
impl FakePrompt {
    async fn prompt(
        &self,
        _window_id: &str,
        #[zbus(object_server)] server: &ObjectServer,
        #[zbus(signal_emitter)] emitter: SignalEmitter<'_>,
    ) -> fdo::Result<()> {
        self.state.lock().unwrap().locked = false;
        announce(server).await;
        let done = Value::from(self.objects.clone());
        Self::completed(&emitter, false, done).await?;
        Ok(())
    }

    fn dismiss(&self) {}

    #[zbus(signal)]
    async fn completed(
        emitter: &SignalEmitter<'_>,
        dismissed: bool,
        result: Value<'_>,
    ) -> zbus::Result<()>;
}

pub struct FakeCollection(Shared);

impl FakeCollection {
    fn item_path(id: u32) -> OwnedObjectPath {
        path(format!("{COLLECTION}/{id}"))
    }
}

#[interface(name = "org.freedesktop.Secret.Collection")]
impl FakeCollection {
    fn search_items(&self, attributes: HashMap<String, String>) -> Vec<OwnedObjectPath> {
        let s = self.0.lock().unwrap();
        s.items
            .iter()
            .filter(|(_, a, _)| attributes.iter().all(|(k, v)| a.get(k) == Some(v)))
            .map(|(id, _, _)| Self::item_path(*id))
            .collect()
    }

    async fn create_item(
        &self,
        properties: HashMap<String, OwnedValue>,
        secret: Secret,
        replace: bool,
        #[zbus(object_server)] server: &ObjectServer,
    ) -> fdo::Result<(OwnedObjectPath, OwnedObjectPath)> {
        let attrs: HashMap<String, String> = properties
            .get("org.freedesktop.Secret.Item.Attributes")
            .and_then(|v| HashMap::try_from(v.try_clone().ok()?).ok())
            .unwrap_or_default();
        let id = {
            let mut s = self.0.lock().unwrap();
            if s.locked {
                return Err(fdo::Error::AccessDenied("locked".into()));
            }
            if replace && let Some(i) = s.items.iter_mut().find(|(_, a, _)| *a == attrs) {
                i.2 = secret.2;
                return Ok((Self::item_path(i.0), root()));
            }
            s.next += 1;
            let id = s.next;
            s.items.push((id, attrs, secret.2));
            id
        };
        let item = FakeItem {
            state: self.0.clone(),
            id,
        };
        server.at(Self::item_path(id), item).await?;
        Ok((Self::item_path(id), root()))
    }

    #[zbus(property)]
    fn locked(&self) -> bool {
        self.0.lock().unwrap().locked
    }

    #[zbus(property)]
    fn label(&self) -> String {
        "Login".into()
    }

    #[zbus(property)]
    fn items(&self) -> Vec<OwnedObjectPath> {
        let s = self.0.lock().unwrap();
        s.items
            .iter()
            .map(|(id, _, _)| Self::item_path(*id))
            .collect()
    }
}

pub struct FakeItem {
    state: Shared,
    id: u32,
}

#[interface(name = "org.freedesktop.Secret.Item")]
impl FakeItem {
    fn get_secret(&self, session: OwnedObjectPath) -> fdo::Result<(Secret,)> {
        let s = self.state.lock().unwrap();
        if s.locked {
            return Err(fdo::Error::AccessDenied("locked".into()));
        }
        if !s.open.contains(&session) {
            return Err(fdo::Error::Failed("no such session".into()));
        }
        let (_, _, v) = s.items.iter().find(|(id, _, _)| *id == self.id).unwrap();
        Ok(((session, Vec::new(), v.clone(), "text/plain".into()),))
    }

    fn delete(&self) -> fdo::Result<OwnedObjectPath> {
        let mut s = self.state.lock().unwrap();
        if s.locked {
            return Err(fdo::Error::AccessDenied("locked".into()));
        }
        s.items.retain(|(id, _, _)| *id != self.id);
        Ok(root())
    }

    #[zbus(property)]
    fn locked(&self) -> bool {
        self.state.lock().unwrap().locked
    }
}

/// Puts an item in without going through a client (it was stored before).
pub async fn seed(server: &Connection, state: &Shared, attrs: &[(&str, &str)], secret: &str) {
    let id = {
        let mut s = state.lock().unwrap();
        s.next += 1;
        let id = s.next;
        let a = attrs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        s.items.push((id, a, secret.as_bytes().to_vec()));
        id
    };
    let item = FakeItem {
        state: state.clone(),
        id,
    };
    server
        .object_server()
        .at(FakeCollection::item_path(id), item)
        .await
        .unwrap();
}
