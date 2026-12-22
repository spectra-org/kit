//! The chooser against the fake portal on a private bus. Skipped without a
//! `dbus-daemon` on PATH (the Nix build sandbox); the dev shell has one.

use super::{Ask, Error, Kind, Picked, pick};
use crate::fake::{Answer, Asked, FakePortal, private_bus};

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

async fn connect(address: &str) -> zbus::Connection {
    zbus::connection::Builder::address(address)
        .build()
        .await
        .unwrap()
}

fn ask(kind: Kind, title: &str, folder: &str) -> Ask {
    Ask {
        kind,
        title: title.into(),
        parent: "wayland:1".into(),
        folder: folder.into(),
    }
}

#[spectra_rt::test]
async fn files_a_folder_and_where_to_save() {
    let bus = bus_or_skip!();
    let conn = connect(&bus.address).await;
    let uris = vec![
        "file:///home/me/a%20b.jpg".to_string(),
        "file:///c.pdf".into(),
    ];
    let fake = FakePortal::start(&bus.address, Answer::Uris(uris.clone())).await;
    let open = ask(Kind::Open, "Attach files", "/home/me");
    assert_eq!(pick(&conn, &open).await, Ok(Picked::Uris(uris)));
    fake.answer(Answer::Uris(vec!["file:///dl".into()]));
    let folder = ask(Kind::Folder, "Save all", "");
    assert_eq!(
        pick(&conn, &folder).await,
        Ok(Picked::Uris(vec!["file:///dl".into()]))
    );
    let name = "plan v2.pdf".to_string();
    let save = ask(Kind::Save { name: name.clone() }, "Save", "/dl");
    pick(&conn, &save).await.unwrap();
    let parent = "wayland:1".to_string();
    assert_eq!(
        fake.asked(),
        [
            Asked {
                method: "OpenFile".into(),
                parent: parent.clone(),
                title: "Attach files".into(),
                multiple: true,
                folder: "/home/me".into(),
                ..Default::default()
            },
            Asked {
                method: "OpenFile".into(),
                parent: parent.clone(),
                title: "Save all".into(),
                directory: true,
                ..Default::default()
            },
            Asked {
                method: "SaveFile".into(),
                parent,
                title: "Save".into(),
                name,
                folder: "/dl".into(),
                ..Default::default()
            },
        ]
    );
}

#[spectra_rt::test]
async fn no_portal_a_cancel_and_a_failure() {
    let bus = bus_or_skip!();
    let conn = connect(&bus.address).await;
    let open = ask(Kind::Open, "Open", "");
    let none = pick(&conn, &open).await.unwrap_err();
    assert_eq!(none, Error::NoPortal);
    assert!(none.unavailable());
    let fake = FakePortal::start(&bus.address, Answer::Cancel).await;
    assert_eq!(pick(&conn, &open).await, Ok(Picked::Cancelled));
    fake.answer(Answer::Fail);
    let failed = pick(&conn, &open).await.unwrap_err();
    assert!(!failed.unavailable(), "{failed}");
}
