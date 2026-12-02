//! Which qs `<app> app` runs (spectra-music, spectra-calendar), so it works from any terminal (also
//! outside the dev shell, where qs is not on PATH): `--qs`, else
//! `SPECTRA_QS` (the package's wrapper), else the qs of the running app (a
//! `qs ipc` call wants the same Quickshell), else qs on PATH, else the path
//! baked in at build time (`SPECTRA_QS_FALLBACK`, from the dev shell), else
//! plain `qs`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// What the pick looks at (tests give their own).
pub struct Inputs {
    pub flag: Option<PathBuf>,
    pub env: Option<OsString>,
    pub running: Option<PathBuf>,
    pub path: Option<OsString>,
    pub baked: Option<&'static str>,
}

/// The qs for `entry`, from this process's surroundings.
pub fn qs_for(flag: Option<PathBuf>, entry: &Path) -> PathBuf {
    pick(Inputs {
        flag,
        env: std::env::var_os("SPECTRA_QS"),
        running: running_qs(Path::new("/proc"), entry),
        path: std::env::var_os("PATH"),
        baked: option_env!("SPECTRA_QS_FALLBACK"),
    })
}

pub fn pick(i: Inputs) -> PathBuf {
    if let Some(f) = i.flag {
        return f;
    }
    if let Some(e) = i.env.filter(|e| !e.is_empty()) {
        return e.into();
    }
    if let Some(r) = i.running.filter(|r| r.is_file()) {
        return r;
    }
    if let Some(path) = i.path {
        for dir in std::env::split_paths(&path) {
            let c = dir.join("qs");
            if c.is_file() {
                return c;
            }
        }
    }
    match i.baked {
        Some(b) if Path::new(b).is_file() => b.into(),
        _ => "qs".into(),
    }
}

/// The qs a running app was started with: a process (under `proc`) whose
/// command line has `-p <entry>`; its argv[0] when that is an absolute
/// path (a Nix wrapper keeps its own path there), else its executable.
/// Only command lines are read, never environments.
pub fn running_qs(proc: &Path, entry: &Path) -> Option<PathBuf> {
    let want = entry.as_os_str().as_encoded_bytes();
    for d in std::fs::read_dir(proc).ok()?.flatten() {
        let name = d.file_name();
        if !name.to_string_lossy().bytes().all(|b| b.is_ascii_digit()) {
            continue;
        }
        let Ok(cmd) = std::fs::read(d.path().join("cmdline")) else {
            continue;
        };
        let args: Vec<&[u8]> = cmd.split(|b| *b == 0).collect();
        let same = |a: &[u8]| {
            a == want
                || (a.starts_with(b"/")
                    && std::fs::canonicalize(Path::new(&*String::from_utf8_lossy(a)))
                        .is_ok_and(|c| c == entry))
        };
        let is_app = args.windows(2).any(|w| w[0] == b"-p" && same(w[1]))
            && !args.iter().any(|a| *a == b"ipc" || *a == b"list");
        if !is_app {
            continue;
        }
        let argv0 = PathBuf::from(String::from_utf8_lossy(args[0]).into_owned());
        if argv0.is_absolute() && argv0.is_file() {
            return Some(argv0);
        }
        if let Ok(exe) = std::fs::read_link(d.path().join("exe")) {
            return Some(exe);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(dir: &Path, name: &str) -> PathBuf {
        let p = dir.join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "").unwrap();
        p
    }

    fn none() -> Inputs {
        Inputs {
            flag: None,
            env: None,
            running: None,
            path: None,
            baked: None,
        }
    }

    #[test]
    fn flag_then_env_then_running_then_path_then_baked() {
        let t = tempfile::tempdir().unwrap();
        let running = file(t.path(), "run/qs");
        let on_path = file(t.path(), "bin/qs");
        let baked: &'static str = file(t.path(), "baked/qs")
            .to_str()
            .unwrap()
            .to_string()
            .leak();
        let path = Some(t.path().join("bin").into_os_string());
        let all = || Inputs {
            flag: Some("/f/qs".into()),
            env: Some("/e/qs".into()),
            running: Some(running.clone()),
            path: path.clone(),
            baked: Some(baked),
        };
        assert_eq!(pick(all()), PathBuf::from("/f/qs"));
        assert_eq!(
            pick(Inputs {
                flag: None,
                ..all()
            }),
            PathBuf::from("/e/qs")
        );
        let no_env = || Inputs {
            flag: None,
            env: Some("".into()),
            ..all()
        };
        assert_eq!(pick(no_env()), running);
        assert_eq!(
            pick(Inputs {
                running: Some(t.path().join("gone")),
                ..no_env()
            }),
            on_path
        );
        assert_eq!(
            pick(Inputs {
                running: None,
                path: Some("/nonexistent".into()),
                ..no_env()
            }),
            PathBuf::from(baked)
        );
        assert_eq!(pick(none()), PathBuf::from("qs"));
        assert_eq!(
            pick(Inputs {
                baked: Some("/nope/qs"),
                ..none()
            }),
            PathBuf::from("qs")
        );
    }

    fn proc_entry(proc: &Path, pid: &str, args: &[&str]) {
        let d = proc.join(pid);
        std::fs::create_dir_all(&d).unwrap();
        let mut c = args.join("\0");
        c.push('\0');
        std::fs::write(d.join("cmdline"), c).unwrap();
    }

    #[test]
    fn the_running_apps_qs_is_found_by_its_entry() {
        let t = tempfile::tempdir().unwrap();
        let proc = t.path().join("proc");
        let qs = file(t.path(), "store/bin/qs");
        let q = qs.to_str().unwrap();
        let entry = Path::new("/shell/music-app.qml");
        proc_entry(&proc, "self", &[q, "-p", "/shell/music-app.qml"]);
        proc_entry(&proc, "10", &[q, "ipc", "-p", "/shell/music-app.qml"]);
        proc_entry(&proc, "11", &[q, "-p", "/other/shell.qml"]);
        assert_eq!(running_qs(&proc, entry), None);
        proc_entry(&proc, "12", &[q, "-p", "/shell/music-app.qml"]);
        assert_eq!(running_qs(&proc, entry), Some(qs));
        assert_eq!(running_qs(&t.path().join("none"), entry), None);
    }

    #[test]
    fn a_relative_argv0_takes_the_executable() {
        let t = tempfile::tempdir().unwrap();
        let proc = t.path().join("proc");
        let qs = file(t.path(), "real/qs");
        proc_entry(&proc, "7", &["qs", "-p", "/a/music-app.qml"]);
        std::os::unix::fs::symlink(&qs, proc.join("7/exe")).unwrap();
        assert_eq!(running_qs(&proc, Path::new("/a/music-app.qml")), Some(qs));
    }
}
