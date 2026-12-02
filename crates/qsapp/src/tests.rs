use super::*;
use std::os::unix::fs::PermissionsExt;

const MUSIC: Spec = Spec {
    name: "music app",
    entry: "music-app.qml",
    target: "musicapp",
    shell_id: "spectra-music",
    shell_dir_env: "SPECTRA_MUSIC_SHELL_DIR",
    beside: &["../share/spectra-music/shell", "../../shell"],
    fallback: "shell",
    service_env: "SPECTRA_MUSIC",
};

const CALENDAR: Spec = Spec {
    name: "calendar app",
    entry: "calendar-app.qml",
    target: "calendarapp",
    shell_id: "spectra-calendar",
    shell_dir_env: "SPECTRA_CALENDAR_SHELL_DIR",
    beside: &["../share/spectra-calendar/shell", "../../shell"],
    fallback: "shell",
    service_env: "SPECTRA_CALENDAR",
};

/// A fake qs: `list` prints list.json (else `[]`, not logged); `ipc` exits
/// with `ipc_code` and logs its args; `-p` logs
/// its args and exits.
fn fake_qs(dir: &Path, ipc_code: i32) -> PathBuf {
    let qs = dir.join("qs");
    let calls = dir.join("calls");
    std::fs::write(
        &qs,
        format!(
            "#!/bin/sh\n[ \"$1\" = --probe ] && exit 0\nif [ \"$1\" = list ]; then cat '{list}' 2>/dev/null || echo '[]'; exit 0; fi\necho \"$*\" >> '{}'\n[ \"$1\" = ipc ] && exit {ipc_code}\necho started\nexit 0\n",
            calls.display(),
            list = dir.join("list.json").display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&qs, std::fs::Permissions::from_mode(0o755)).unwrap();
    // Another test thread forking while the script was open for writing
    // makes running it fail for a moment (ETXTBSY): wait until it runs.
    for _ in 0..100 {
        if Command::new(&qs).arg("--probe").status().is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    qs
}

fn shell_dir(spec: &Spec, dir: &Path) -> PathBuf {
    let s = dir.join("shell");
    std::fs::create_dir_all(&s).unwrap();
    std::fs::write(s.join(spec.entry), "").unwrap();
    s.canonicalize().unwrap()
}

/// The fake's log (complete once `run` returns, when nothing was started).
fn calls(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("calls")).unwrap_or_default()
}

#[test]
fn a_running_app_is_asked() {
    for spec in [MUSIC, CALENDAR] {
        let t = tempfile::tempdir().unwrap();
        let qs = fake_qs(t.path(), 0);
        let s = shell_dir(&spec, t.path());
        let log = t.path().join("state/app.log");
        assert_eq!(
            run(&spec, &qs, &s, Verb::Toggle, &log).unwrap(),
            Outcome::Asked
        );
        let e = s.join(spec.entry);
        assert_eq!(
            calls(t.path()),
            format!("ipc -p {} call {} toggle\n", e.display(), spec.target)
        );
        assert!(!log.exists());
    }
}

#[test]
fn none_running_starts_it_with_its_log() {
    for spec in [MUSIC, CALENDAR] {
        let t = tempfile::tempdir().unwrap();
        let qs = fake_qs(t.path(), 255);
        let s = shell_dir(&spec, t.path());
        let log = t.path().join("state/app.log");
        assert!(matches!(
            run(&spec, &qs, &s, Verb::Open, &log).unwrap(),
            Outcome::Started(_)
        ));
        let e = s.join(spec.entry);
        let mut c = String::new();
        for _ in 0..100 {
            c = calls(t.path());
            if c.lines().count() >= 2 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(
            c,
            format!(
                "ipc -p {e} call {} open\n-p {e}\n",
                spec.target,
                e = e.display()
            )
        );
        let mut ok = false;
        for _ in 0..100 {
            if std::fs::read_to_string(&log).unwrap_or_default() == "started\n" {
                ok = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(ok, "the app's output did not reach its log");
    }
}

#[test]
fn close_never_starts_it() {
    let t = tempfile::tempdir().unwrap();
    let qs = fake_qs(t.path(), 255);
    let s = shell_dir(&CALENDAR, t.path());
    let log = t.path().join("app.log");
    assert_eq!(
        run(&CALENDAR, &qs, &s, Verb::Close, &log).unwrap(),
        Outcome::NotRunning
    );
    assert_eq!(calls(t.path()).lines().count(), 1);
}

#[test]
fn quit_asks_the_app_and_never_starts_it() {
    let t = tempfile::tempdir().unwrap();
    let qs = fake_qs(t.path(), 0);
    let s = shell_dir(&MUSIC, t.path());
    let log = t.path().join("app.log");
    assert_eq!(
        run(&MUSIC, &qs, &s, Verb::Quit, &log).unwrap(),
        Outcome::Asked
    );
    let e = s.join("music-app.qml");
    assert_eq!(
        calls(t.path()),
        format!("ipc -p {} call musicapp quit\n", e.display())
    );
    let t = tempfile::tempdir().unwrap();
    let qs = fake_qs(t.path(), 255);
    let s = shell_dir(&MUSIC, t.path());
    assert_eq!(
        run(&MUSIC, &qs, &s, Verb::Quit, &log).unwrap(),
        Outcome::NotRunning
    );
    assert_eq!(calls(t.path()).lines().count(), 1);
}

#[test]
fn a_shell_dir_without_the_app_is_an_error() {
    for spec in [MUSIC, CALENDAR] {
        let t = tempfile::tempdir().unwrap();
        let qs = fake_qs(t.path(), 0);
        let e = run(&spec, &qs, t.path(), Verb::Open, &t.path().join("l")).unwrap_err();
        assert!(
            e.to_string().contains(&format!("no {} at", spec.name)),
            "{e}"
        );
        assert!(e.to_string().contains(spec.shell_dir_env), "{e}");
    }
}

#[test]
fn verbs_parse() {
    assert_eq!(Verb::parse("open"), Some(Verb::Open));
    assert_eq!(Verb::parse("toggle"), Some(Verb::Toggle));
    assert_eq!(Verb::parse("close"), Some(Verb::Close));
    assert_eq!(Verb::parse("quit"), Some(Verb::Quit));
    assert_eq!(Verb::parse("--qs"), None);
}

#[test]
fn args_parse() {
    let p = |a: &[&str]| Args::parse(a.iter().map(|s| s.to_string()));
    assert_eq!(
        p(&[]).unwrap(),
        Args {
            verb: Verb::Open,
            qs: None,
            shell_dir: None
        }
    );
    assert_eq!(
        p(&["toggle", "--qs", "/q", "--shell-dir", "/s"]).unwrap(),
        Args {
            verb: Verb::Toggle,
            qs: Some("/q".into()),
            shell_dir: Some("/s".into())
        }
    );
    assert!(p(&["--qs"]).is_err());
    assert!(p(&["dance"]).is_err());
}

#[test]
fn instances_of_another_build_are_found_by_their_entry() {
    let t = tempfile::tempdir().unwrap();
    let s = shell_dir(&MUSIC, t.path());
    let e = s.join(MUSIC.entry);
    let json = format!(
        r#"[{{"config_path":"{}","pid":10,"shell_id":"spectra-music"}},
            {{"config_path":"/nix/store/old-spectra-music/share/spectra-music/shell/music-app.qml","pid":11,"shell_id":"spectra-music"}},
            {{"config_path":"/other/shell.qml","pid":12,"shell_id":"abc"}}]"#,
        e.display()
    );
    assert_eq!(others_in(json.as_bytes(), "spectra-music", &e), vec![11]);
    assert_eq!(others_in(b"[]", "spectra-music", &e), Vec::<u32>::new());
    assert_eq!(
        others_in(b"not json", "spectra-music", &e),
        Vec::<u32>::new()
    );
}

/// 108: the app of another build (here an older store path) is never asked:
/// ours starts (its claim() has the other one quit).
#[test]
fn another_build_is_not_asked_ours_starts() {
    let t = tempfile::tempdir().unwrap();
    let qs = fake_qs(t.path(), 0);
    let s = shell_dir(&MUSIC, t.path());
    std::fs::write(
        t.path().join("list.json"),
        r#"[{"config_path":"/nix/store/old/share/spectra-music/shell/music-app.qml","pid":11,"shell_id":"spectra-music"}]"#,
    )
    .unwrap();
    let log = t.path().join("state/app.log");
    assert!(matches!(
        run(&MUSIC, &qs, &s, Verb::Toggle, &log).unwrap(),
        Outcome::Started(_)
    ));
    let e = s.join(MUSIC.entry);
    let mut c = String::new();
    for _ in 0..100 {
        c = calls(t.path());
        if !c.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(c, format!("-p {}\n", e.display()));
    // Close and quit still go to it.
    let t2 = tempfile::tempdir().unwrap();
    let qs = fake_qs(t2.path(), 0);
    std::fs::copy(t.path().join("list.json"), t2.path().join("list.json")).unwrap();
    assert_eq!(
        run(&MUSIC, &qs, &s, Verb::Close, &log).unwrap(),
        Outcome::Asked
    );
}
