//! The portal watcher against a fake portal on a private bus (a
//! `dbus-daemon` of its own with no service files: nothing real is
//! activated, the session bus is never touched). Skipped without a
//! `dbus-daemon` on PATH (the Nix sandbox); the dev shell has one.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use zbus::{OwnedVariant, Variant, fdo, interface};

use super::{Appearance, NS, PATH, watch};

#[test]
fn values_map_to_the_line() {
    let mut a = Appearance::default();
    assert_eq!(a.line(), r#"{"accent":null,"dark":null}"#);
    assert!(a.set("color-scheme", &Variant::from(1u32)));
    assert!(a.set(
        "accent-color",
        &Variant::from((61.0 / 255.0, 174.0 / 255.0, 233.0 / 255.0))
    ));
    assert_eq!(a.line(), r##"{"accent":"#3daee9","dark":true}"##);
    a.set("color-scheme", &Variant::from(2u32));
    assert_eq!(a.dark, Some(false));
    a.set("color-scheme", &Variant::from(0u32));
    assert_eq!(a.dark, None, "no preference");
    // Out of range: the desktop has no accent.
    a.set("accent-color", &Variant::from((-1f64, 0f64, 0f64)));
    assert_eq!(a.accent, None);
    assert!(!a.set("contrast", &Variant::from(1u32)));
}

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
    std::fs::write(
        &conf,
        format!(
            "<!DOCTYPE busconfig PUBLIC \"-//freedesktop//DTD D-Bus Bus Configuration 1.0//EN\" \
             \"http://www.freedesktop.org/standards/dbus/1.0/busconfig.dtd\">\
             <busconfig><type>session</type><listen>unix:dir={}</listen>\
             <auth>EXTERNAL</auth><policy context=\"default\">\
             <allow send_destination=\"*\"/><allow receive_sender=\"*\"/><allow own=\"*\"/></policy></busconfig>",
            dir.path().display()
        ),
    )
    .unwrap();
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

/// An old portal: `Read` only (no `ReadOne`), the value in two variants.
struct FakePortal;

#[interface(name = "org.freedesktop.portal.Settings")]
impl FakePortal {
    fn read(&self, namespace: String, key: String) -> fdo::Result<OwnedVariant> {
        let v = match (namespace.as_str(), key.as_str()) {
            (NS, "color-scheme") => Variant::from(1u32),
            (NS, "accent-color") => Variant::from((0.5f64, 0.25f64, 1.0f64)),
            _ => return Err(fdo::Error::Failed("unknown".into())),
        };
        Ok(OwnedVariant::try_from(Variant::Variant(Box::new(v))).unwrap())
    }
}

/// The lines written so far.
#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);

impl Write for Lines {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Lines {
    async fn wait_for(&self, n: usize) -> Vec<String> {
        for _ in 0..100 {
            let text = String::from_utf8(self.0.lock().unwrap().clone()).unwrap();
            let lines: Vec<String> = text.lines().map(str::to_owned).collect();
            if lines.len() >= n {
                return lines;
            }
            spectra_rt::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("fewer than {n} lines");
    }
}

#[spectra_rt::test]
async fn reads_the_portal_and_follows_its_changes() {
    let Some(bus) = private_bus() else {
        eprintln!("no dbus-daemon on PATH: skipped");
        return;
    };
    let server = zbus::connection::Builder::address(bus.address.as_str())
        .name("org.freedesktop.portal.Desktop")
        .serve_at(PATH, FakePortal)
        .build()
        .await
        .unwrap();
    let client = zbus::connection::Builder::address(bus.address.as_str())
        .build()
        .await
        .unwrap();
    let lines = Lines::default();
    let mut out = lines.clone();
    let task = spectra_rt::spawn(async move { watch(&client, &mut out).await });
    let got = lines.wait_for(1).await;
    assert_eq!(got[0], r##"{"accent":"#8040ff","dark":true}"##);

    let emit = |key: &'static str, v: Variant<'static>| {
        let server = server.clone();
        async move {
            server
                .emit_signal(
                    None::<&str>,
                    PATH,
                    "org.freedesktop.portal.Settings",
                    "SettingChanged",
                    &(NS, key, v),
                )
                .await
                .unwrap()
        }
    };
    // Another namespace and an unchanged value write nothing.
    server
        .emit_signal(
            None::<&str>,
            PATH,
            "org.freedesktop.portal.Settings",
            "SettingChanged",
            &("org.kde.kdeglobals", "x", Variant::from(2u32)),
        )
        .await
        .unwrap();
    emit("color-scheme", Variant::from(1u32)).await;
    emit("color-scheme", Variant::from(2u32)).await;
    let got = lines.wait_for(2).await;
    assert_eq!(got.len(), 2);
    assert_eq!(got[1], r##"{"accent":"#8040ff","dark":false}"##);
    drop(task);
}
