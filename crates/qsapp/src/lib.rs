//! `spectra-qsapp` (103, from spectra-music's `app` command of 082, 083): an
//! app window that is its own Quickshell process, `qs -p <app dir>/<entry>`
//! (the app's shell dir in the repo, share/<app>/shell in the package). It
//! gets the service binary in an env var (this binary), so it can start the
//! service when none answers. A running one is asked over Quickshell IPC
//! (`qs ipc -p <entry> call <target> <verb>`, which fails when none runs);
//! else open and toggle start it detached. The app itself makes sure only
//! one runs (an older one is raised, the new one quits). One of another
//! build (108: started from another entry, e.g. an older store path) is
//! never asked: ours starts, and the app's claim has that one quit.
//!
//! A kit crate: the app names come in a [`Spec`].

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::Context;

pub mod portal;
pub mod qs;
mod verb;

pub use verb::{Args, Verb};

/// Set for the app's qs: the app's binary (the service's), whose
/// `app colours` the QML kit's Theme runs.
pub const APP_BIN_ENV: &str = "SPECTRA_APP_BIN";

/// What differs between apps.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    /// For messages: "music app".
    pub name: &'static str,
    /// The entry file in the shell dir: "music-app.qml".
    pub entry: &'static str,
    /// The QML IpcHandler target: "musicapp".
    pub target: &'static str,
    /// The app's Quickshell ShellId: "spectra-music" (108: instances of it
    /// from another entry are another build).
    pub shell_id: &'static str,
    /// Overrides the shell dir: "SPECTRA_MUSIC_SHELL_DIR".
    pub shell_dir_env: &'static str,
    /// Shell dirs relative to the binary's dir, tried in order: the
    /// package's "../share/spectra-music/shell", the repo's
    /// "../../shell" (target/debug).
    pub beside: &'static [&'static str],
    /// Last resort, relative to the current dir: "shell".
    pub fallback: &'static str,
    /// How the app finds the service binary: "SPECTRA_MUSIC" (set to this
    /// binary when unset).
    pub service_env: &'static str,
}

/// This binary's dir (a binary replaced while running reads as
/// "<path> (deleted)").
fn own_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let s = exe.to_string_lossy();
    let exe = match s.strip_suffix(" (deleted)") {
        Some(p) => PathBuf::from(p),
        None => exe,
    };
    exe.parent().map(Path::to_path_buf)
}

impl Spec {
    /// The app's QML: the env var, else beside this binary, else the
    /// fallback under the current dir.
    pub fn default_dir(&self) -> PathBuf {
        if let Some(d) = std::env::var_os(self.shell_dir_env).filter(|v| !v.is_empty()) {
            return d.into();
        }
        if let Some(bin) = own_dir() {
            for rel in self.beside {
                let d = bin.join(rel);
                if d.join(self.entry).exists() {
                    return d;
                }
            }
        }
        PathBuf::from(self.fallback)
    }

    /// The app's entry file in a shell dir.
    pub fn entry(&self, shell_dir: &Path) -> PathBuf {
        shell_dir.join(self.entry)
    }
}

/// The pids of running instances of this app (`spec.shell_id`) from another
/// build (108): started from an entry other than `entry` (another store
/// path, the dev checkout). `qs list -a -j`; nothing when it fails.
fn other_builds(spec: &Spec, qs: &Path, entry: &Path) -> Vec<u32> {
    let out = Command::new(qs)
        .args(["list", "-a", "-j"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    match out {
        Ok(o) if o.status.success() => others_in(&o.stdout, spec.shell_id, entry),
        _ => Vec::new(),
    }
}

/// [`other_builds`] from `qs list -a -j`'s output.
pub fn others_in(json: &[u8], shell_id: &str, entry: &Path) -> Vec<u32> {
    let Ok(serde_json::Value::Array(all)) = serde_json::from_slice(json) else {
        return Vec::new();
    };
    all.iter()
        .filter(|i| i["shell_id"].as_str() == Some(shell_id))
        .filter_map(|i| {
            let p = Path::new(i["config_path"].as_str()?);
            let p = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
            (p != entry).then(|| i["pid"].as_u64().map(|n| n as u32))?
        })
        .collect()
}

/// Asks a running app; true when one answered.
fn ask(spec: &Spec, qs: &Path, entry: &Path, verb: Verb) -> anyhow::Result<bool> {
    let st = Command::new(qs)
        .arg("ipc")
        .arg("-p")
        .arg(entry)
        .args(["call", spec.target, verb.ipc()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .with_context(|| format!("running {}", qs.display()))?;
    Ok(st.success())
}

/// Starts the app in its own session (not stopped with this terminal or
/// the shell), stdin closed, output to `log` (started over each time).
fn start(spec: &Spec, qs: &Path, entry: &Path, log: &Path) -> anyhow::Result<u32> {
    use std::os::unix::process::CommandExt;
    if let Some(d) = log.parent() {
        std::fs::create_dir_all(d).with_context(|| format!("creating {}", d.display()))?;
    }
    let out = std::fs::File::create(log).with_context(|| format!("opening {}", log.display()))?;
    let mut cmd = Command::new(qs);
    // How the app starts the service: as given (the package's wrapper), else
    // this binary.
    if std::env::var_os(spec.service_env).is_none_or(|v| v.is_empty())
        && let Ok(me) = std::env::current_exe()
    {
        cmd.env(spec.service_env, me);
    }
    // The kit's Theme runs `<it> app colours` for the desktop's colours (179).
    match std::env::var_os(spec.service_env).filter(|v| !v.is_empty()) {
        Some(bin) => cmd.env(APP_BIN_ENV, bin),
        None => match std::env::current_exe() {
            Ok(me) => cmd.env(APP_BIN_ENV, me),
            Err(_) => &mut cmd,
        },
    };
    cmd.arg("-p")
        .arg(entry)
        .stdin(Stdio::null())
        .stdout(out.try_clone()?)
        .stderr(out);
    // SAFETY: setsid is async-signal-safe and touches no shared state.
    unsafe {
        cmd.pre_exec(|| rustix::process::setsid().map(|_| ()).map_err(Into::into));
    }
    let child = cmd
        .spawn()
        .with_context(|| format!("starting {}", qs.display()))?;
    Ok(child.id())
}

/// What happened, for the user.
#[derive(PartialEq, Eq, Debug)]
pub enum Outcome {
    Asked,
    NotRunning,
    Started(u32),
}

/// Asks the running app, else starts it (not for Close or Quit).
pub fn run(
    spec: &Spec,
    qs: &Path,
    shell_dir: &Path,
    verb: Verb,
    log: &Path,
) -> anyhow::Result<Outcome> {
    if verb == Verb::Colours {
        portal::colours()?;
        return Ok(Outcome::Asked);
    }
    let entry = spec.entry(shell_dir);
    let entry = std::fs::canonicalize(&entry).with_context(|| {
        format!(
            "no {} at {} (set --shell-dir or {})",
            spec.name,
            entry.display(),
            spec.shell_dir_env
        )
    })?;
    // 108: an app of another build is never asked (it would be raised and
    // the update not seen); ours starts and its claim() has that one quit.
    if matches!(verb, Verb::Open | Verb::Toggle) {
        let other = other_builds(spec, qs, &entry);
        if !other.is_empty() {
            eprintln!(
                "The running {} is another build (pid {}); starting this one, it quits.",
                spec.name, other[0]
            );
            return Ok(Outcome::Started(start(spec, qs, &entry, log)?));
        }
    }
    if ask(spec, qs, &entry, verb)? {
        return Ok(Outcome::Asked);
    }
    if matches!(verb, Verb::Close | Verb::Quit) {
        return Ok(Outcome::NotRunning);
    }
    Ok(Outcome::Started(start(spec, qs, &entry, log)?))
}

/// The whole `<app> app` command: the shell dir (given or default), the qs
/// for it, then [`run`]; prints what happened. `log`: the app's output.
pub fn command(spec: &Spec, args: Args, log: &Path) -> anyhow::Result<()> {
    if args.verb == Verb::Colours {
        return portal::colours();
    }
    let dir = args.shell_dir.unwrap_or_else(|| spec.default_dir());
    let entry = spec.entry(&dir);
    let entry = std::fs::canonicalize(&entry).unwrap_or(entry);
    let qs = qs::qs_for(args.qs, &entry);
    match run(spec, &qs, &dir, args.verb, log)? {
        Outcome::Asked => {}
        Outcome::NotRunning => println!("The {} is not running.", spec.name),
        Outcome::Started(pid) => {
            let mut name = spec.name.to_string();
            if let Some(c) = name.get_mut(..1) {
                c.make_ascii_uppercase();
            }
            println!("{name} started (pid {pid}), log: {}", log.display())
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
