//! Starting a service: detached in its own session (a terminal, the shell or
//! the daemon going away never stops it), stdin closed, output appended to a
//! log. Credentials never go on its command line or environment.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::App;
use crate::env::{Env, set};

pub use spectra_build::{Ask, Build, Diff, Once, compare, why};

/// The log is started over once it is bigger than this.
const LOG_MAX: u64 = 1024 * 1024;

impl App {
    /// The service binary: `bin_env`, else `bin` in `beside` (the caller's own
    /// bin dir, e.g. target/debug or the package's bin) when it is there, else
    /// `bin` on PATH.
    pub fn service_binary(&self, env: Env, beside: Option<&Path>) -> PathBuf {
        if let Some(p) = set(env, self.bin_env) {
            return p.into();
        }
        if let Some(d) = beside {
            let p = d.join(self.bin);
            if p.is_file() {
                return p;
            }
        }
        self.bin.into()
    }

    /// How [`App::start_service`] starts it: the systemctl arguments when
    /// managed, else `None` (spawn it). A take-over is `reload-or-restart`:
    /// a running unit hands over in its reload, a stopped one starts.
    pub fn systemctl_args(&self, env: Env, args: &[&str]) -> Option<Vec<&'static str>> {
        if !managed(env) {
            return None;
        }
        let verb = if args.contains(&"--take-over") {
            "reload-or-restart"
        } else {
            "start"
        };
        Some(vec!["--user", "--no-block", verb, self.unit])
    }

    /// Starts the service (`bin args…`): through systemd when a unit owns it
    /// (a missing unit falls back), else detached with output appended to `log`.
    pub fn start_service(
        &self,
        env: Env,
        bin: &Path,
        args: &[&str],
        log: &Path,
    ) -> std::io::Result<()> {
        if let Some(a) = self.systemctl_args(env, args) {
            let st = Command::new("systemctl")
                .args(&a)
                .stdin(Stdio::null())
                .status()?;
            if st.success() {
                return Ok(());
            }
            // No such unit: this app is not enabled in home-manager.
            eprintln!(
                "systemctl {} failed ({st}); starting it directly",
                a.join(" ")
            );
        }
        spawn_detached(bin, args, log).map(|_| ())
    }
}

/// Whether systemd user units own the services: `SPECTRA_SERVICES=systemd`
/// (the home-manager module); `spectra-org/shell/tools/dev` sets `spawn`.
pub fn managed(env: Env) -> bool {
    env("SPECTRA_SERVICES").is_some_and(|v| v == "systemd")
}

/// The directory of the running executable (a rebuilt, deleted one: where it was).
pub fn own_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let s = exe.to_string_lossy();
    let exe = match s.strip_suffix(" (deleted)") {
        Some(p) => PathBuf::from(p),
        None => exe,
    };
    exe.parent().map(Path::to_path_buf)
}

/// Starts `bin args…` detached, output appended to `log`; returns its pid.
/// A thread reaps it (no zombie while the caller runs).
pub fn spawn_detached(bin: &Path, args: &[&str], log: &Path) -> std::io::Result<u32> {
    use std::os::unix::process::CommandExt;
    if let Some(d) = log.parent() {
        std::fs::create_dir_all(d)?;
    }
    let big = std::fs::metadata(log).is_ok_and(|m| m.len() > LOG_MAX);
    let out = std::fs::OpenOptions::new()
        .create(true)
        .append(!big)
        .write(true)
        .truncate(big)
        .open(log)?;
    let mut cmd = Command::new(bin);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(out.try_clone()?)
        .stderr(out);
    // SAFETY: setsid is async-signal-safe and touches no shared state.
    unsafe {
        cmd.pre_exec(|| rustix::process::setsid().map(|_| ()).map_err(Into::into));
    }
    let mut child = cmd.spawn()?;
    let pid = child.id();
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(pid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::TEST as APP;
    use std::ffi::OsString;

    #[test]
    fn systemd_owns_the_service_only_when_managed() {
        let none = |_: &str| -> Option<OsString> { None };
        assert_eq!(APP.systemctl_args(&none, &["serve"]), None);
        let spawn =
            |k: &str| -> Option<OsString> { (k == "SPECTRA_SERVICES").then(|| "spawn".into()) };
        assert_eq!(APP.systemctl_args(&spawn, &["serve"]), None);
        let sd =
            |k: &str| -> Option<OsString> { (k == "SPECTRA_SERVICES").then(|| "systemd".into()) };
        assert_eq!(
            APP.systemctl_args(&sd, &["serve"]),
            Some(vec![
                "--user",
                "--no-block",
                "start",
                "spectra-home.service"
            ])
        );
        assert_eq!(
            APP.systemctl_args(&sd, &["serve", "--take-over"]).unwrap()[2],
            "reload-or-restart"
        );
    }

    #[test]
    fn binary_from_env_then_beside_then_path() {
        let none = |_: &str| -> Option<OsString> { None };
        let t = tempfile::tempdir().unwrap();
        assert_eq!(
            APP.service_binary(&none, Some(t.path())),
            PathBuf::from("spectra-home")
        );
        std::fs::write(t.path().join("spectra-home"), "").unwrap();
        assert_eq!(
            APP.service_binary(&none, Some(t.path())),
            t.path().join("spectra-home")
        );
        let set = |k: &str| -> Option<OsString> { (k == "SPECTRA_HOME").then(|| "/x/sm".into()) };
        assert_eq!(
            APP.service_binary(&set, Some(t.path())),
            PathBuf::from("/x/sm")
        );
    }

    #[test]
    fn spawned_output_reaches_the_log() {
        let t = tempfile::tempdir().unwrap();
        let log = t.path().join("d/log");
        spawn_detached(Path::new("/bin/sh"), &["-c", "echo hi"], &log).unwrap();
        for _ in 0..100 {
            if std::fs::read_to_string(&log).unwrap_or_default() == "hi\n" {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        panic!("no output in the log");
    }
}
