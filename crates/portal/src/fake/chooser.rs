//! A fake file chooser portal: `OpenFile` and `SaveFile` answer with the
//! URIs the test set, a cancel, a failure, or never (a chooser left open).
//! The `Response` goes out before the call's reply, on the path the
//! `handle_token` names, as the real portal does.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use zbus::message::Header;
use zbus::{Connection, interface};
use zbus::{OwnedObjectPath, OwnedVariant, Variant};

use crate::{NAME, PATH, REQUEST, request_path};

/// What the chooser does.
#[derive(Clone, Debug)]
pub enum Answer {
    Uris(Vec<String>),
    Cancel,
    Fail,
    /// Stays open.
    Never,
}

/// One call: the method, the parent, the title and the options.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Asked {
    pub method: String,
    pub parent: String,
    pub title: String,
    pub multiple: bool,
    pub directory: bool,
    /// `current_name`.
    pub name: String,
    /// `current_folder`, without its NUL.
    pub folder: String,
}

struct Fake {
    answer: Arc<Mutex<Answer>>,
    asked: Arc<Mutex<Vec<Asked>>>,
}

fn string(o: &HashMap<String, OwnedVariant>, k: &str) -> String {
    o.get(k)
        .and_then(|v| String::try_from(v.try_clone().ok()?).ok())
        .unwrap_or_default()
}

impl Fake {
    async fn answer(
        &self,
        method: &str,
        hdr: &Header<'_>,
        conn: &Connection,
        parent: String,
        title: String,
        o: HashMap<String, OwnedVariant>,
    ) -> OwnedObjectPath {
        let flag = |k: &str| {
            o.get(k)
                .and_then(|v| bool::try_from(v).ok())
                .unwrap_or(false)
        };
        let folder = o
            .get("current_folder")
            .and_then(|v| Vec::<u8>::try_from(v.try_clone().ok()?).ok())
            .map(|b| String::from_utf8_lossy(b.strip_suffix(&[0]).unwrap_or(&b)).into_owned())
            .unwrap_or_default();
        self.asked.lock().unwrap().push(Asked {
            method: method.into(),
            parent,
            title,
            multiple: flag("multiple"),
            directory: flag("directory"),
            name: string(&o, "current_name"),
            folder,
        });
        let token = string(&o, "handle_token");
        let sender = hdr.sender().map(|s| s.to_string()).unwrap_or_default();
        let path = request_path(&sender, &token);
        let (code, uris) = match self.answer.lock().unwrap().clone() {
            Answer::Uris(u) => (0u32, u),
            Answer::Cancel => (1, Vec::new()),
            Answer::Fail => (2, Vec::new()),
            Answer::Never => return OwnedObjectPath::try_from(path).unwrap(),
        };
        let mut results: HashMap<&str, Variant> = HashMap::new();
        if code == 0 {
            results.insert("uris", Variant::from(uris));
        }
        conn.emit_signal(
            Some(sender.as_str()),
            path.as_str(),
            REQUEST,
            "Response",
            &(code, results),
        )
        .await
        .expect("fake portal: Response");
        OwnedObjectPath::try_from(path).unwrap()
    }
}

#[interface(name = "org.freedesktop.portal.FileChooser")]
impl Fake {
    #[zbus(name = "OpenFile")]
    async fn open_file(
        &self,
        #[zbus(header)] hdr: Header<'_>,
        #[zbus(connection)] conn: &Connection,
        parent: String,
        title: String,
        options: HashMap<String, OwnedVariant>,
    ) -> OwnedObjectPath {
        self.answer("OpenFile", &hdr, conn, parent, title, options)
            .await
    }

    #[zbus(name = "SaveFile")]
    async fn save_file(
        &self,
        #[zbus(header)] hdr: Header<'_>,
        #[zbus(connection)] conn: &Connection,
        parent: String,
        title: String,
        options: HashMap<String, OwnedVariant>,
    ) -> OwnedObjectPath {
        self.answer("SaveFile", &hdr, conn, parent, title, options)
            .await
    }
}

/// The portal's name on the bus at `address`, answering as it was told.
pub struct FakePortal {
    _conn: Connection,
    answer: Arc<Mutex<Answer>>,
    asked: Arc<Mutex<Vec<Asked>>>,
}

impl FakePortal {
    pub async fn start(address: &str, answer: Answer) -> FakePortal {
        let answer = Arc::new(Mutex::new(answer));
        let asked = Arc::new(Mutex::new(Vec::new()));
        let fake = Fake {
            answer: answer.clone(),
            asked: asked.clone(),
        };
        let conn = zbus::connection::Builder::address(address)
            .serve_at(PATH, fake)
            .name(NAME)
            .build()
            .await
            .expect("fake portal: bus");
        FakePortal {
            _conn: conn,
            answer,
            asked,
        }
    }

    pub fn answer(&self, a: Answer) {
        *self.answer.lock().unwrap() = a;
    }

    /// Every call so far, oldest first.
    pub fn asked(&self) -> Vec<Asked> {
        self.asked.lock().unwrap().clone()
    }
}
