//! `spectra-build` (108): which build of a binary runs. A service tells its
//! clients in `hello` (`exe`: the real executable's path, `build`: its
//! inode and change time); a client compares that with the binary it would
//! start itself ([`Build::of_binary`]) and has an older install replaced:
//! after `home-manager switch` the daemon runs the new store path while a
//! service of the old one still answers (the bug of 2026-11-23).
//!
//! - [`Diff::Other`]: another install (another store path, the dev checkout
//!   against the package). Always replaced.
//! - [`Diff::Rebuilt`]: the same path, a new file (cargo rebuilt it). The
//!   caller decides (music: only with `player_handover = "build"`).
//! - [`Diff::Unknown`]: one side could not tell (an old service without
//!   `exe` and `build`, a binary that is not there). Never replaced.
//!
//! Nix wrappers (`makeWrapper`) are seen through: `bin/x` is a script that
//! runs `bin/.x-wrapped`, which is what `/proc/self/exe` of the service shows.
//!
//! A kit crate (std only).

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// Which executable a process runs or a binary is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Build {
    /// The real executable's canonical path ("" = unknown).
    pub exe: String,
    /// Inode and change time ("" = unknown): a rebuilt file differs.
    pub id: String,
}

/// How a service's build stands to ours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diff {
    Same,
    Unknown,
    /// The same path, another file (rebuilt in place).
    Rebuilt,
    /// Another install.
    Other,
}

impl Diff {
    /// Another build at all (rebuilt or another install).
    pub fn differs(self) -> bool {
        matches!(self, Diff::Rebuilt | Diff::Other)
    }
}

fn id_of(path: &Path) -> String {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(path)
        .map(|m| format!("{}-{}.{}", m.ino(), m.ctime(), m.ctime_nsec()))
        .unwrap_or_default()
}

impl Build {
    /// This process: `/proc/self/exe` (a file replaced while running reads
    /// as "<path> (deleted)"; its id is still the running file's).
    pub fn running() -> Build {
        let me = Path::new("/proc/self/exe");
        let exe = std::fs::read_link(me)
            .map(|p| {
                let s = p.to_string_lossy();
                s.strip_suffix(" (deleted)").unwrap_or(&s).to_string()
            })
            .unwrap_or_default();
        Build { exe, id: id_of(me) }
    }

    /// The file at `real` (no wrapper resolution).
    pub fn of_file(real: &Path) -> Build {
        match std::fs::canonicalize(real) {
            Ok(c) => Build {
                id: id_of(&c),
                exe: c.to_string_lossy().into_owned(),
            },
            Err(_) => Build::default(),
        }
    }

    /// The binary a client would start (`bin`: a path, or a name looked up
    /// on PATH), through Nix wrappers to the real executable.
    pub fn of_binary(bin: &Path) -> Build {
        match real_exe(bin, std::env::var_os("PATH").as_deref()) {
            Some(p) => Build::of_file(&p),
            None => Build::default(),
        }
    }
}

/// `bin`'s real executable: found on `path` when it is a bare name,
/// canonical, then `.<name>-wrapped` beside it while there is one.
pub fn real_exe(bin: &Path, path: Option<&OsStr>) -> Option<PathBuf> {
    let found = if bin.components().count() == 1 && !bin.is_absolute() {
        std::env::split_paths(path?)
            .map(|d| d.join(bin))
            .find(|p| p.is_file())?
    } else {
        bin.to_path_buf()
    };
    let mut p = std::fs::canonicalize(found).ok()?;
    // makeWrapper may wrap twice (.x-wrapped-wrapped): a few steps at most.
    for _ in 0..4 {
        let (Some(dir), Some(name)) = (p.parent(), p.file_name()) else {
            break;
        };
        let w = dir.join(format!(".{}-wrapped", name.to_string_lossy()));
        if !w.is_file() {
            break;
        }
        p = std::fs::canonicalize(w).ok()?;
    }
    Some(p)
}

/// How `theirs` (the service's hello) stands to `ours` (the binary we
/// would start).
pub fn compare(ours: &Build, theirs: &Build) -> Diff {
    if ours.exe.is_empty() || ours.id.is_empty() {
        return Diff::Unknown;
    }
    if theirs.exe.is_empty() {
        // A service from before 108 tells only its id: another id is
        // another install as far as we can tell.
        return match theirs.id.as_str() {
            "" => Diff::Unknown,
            id if id == ours.id => Diff::Same,
            _ => Diff::Other,
        };
    }
    if theirs.exe != ours.exe {
        return Diff::Other;
    }
    if theirs.id.is_empty() || theirs.id == ours.id {
        Diff::Same
    } else {
        Diff::Rebuilt
    }
}

/// Why a service that said hello should be replaced, if it should: another
/// protocol version, another install, or a rebuild when `rebuilt` counts
/// for the caller.
pub fn why(same_version: bool, diff: Diff, rebuilt: bool) -> Option<&'static str> {
    match diff {
        _ if !same_version => Some("another version"),
        Diff::Other => Some("another install"),
        Diff::Rebuilt if rebuilt => Some("another build"),
        _ => None,
    }
}

/// What a client does about a service's build ([`Once::ask`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Nothing (it matches, or it was asked already).
    No,
    /// Have it replaced now.
    Replace,
    /// Its replacement still differs: leave it (say so once).
    Left,
}

/// Has a client ask for a replacement at most once per mismatch: a
/// replacement that is still another build (a client and a service manager
/// that disagree on the binary) is left alone instead of looping.
#[derive(Debug, Default)]
pub struct Once {
    asked: Option<u32>,
    left: Option<u32>,
}

impl Once {
    /// The service `pid` answered; `replace`: the caller's rule says it
    /// should go (another build, another protocol version). A matching one
    /// resets.
    pub fn ask(&mut self, pid: u32, replace: bool) -> Ask {
        if !replace {
            *self = Once::default();
            return Ask::No;
        }
        match self.asked {
            None => {
                self.asked = Some(pid);
                Ask::Replace
            }
            // The same service again (a reconnect before it went).
            Some(p) if p == pid => Ask::No,
            Some(_) if self.left == Some(pid) => Ask::No,
            Some(_) => {
                self.left = Some(pid);
                Ask::Left
            }
        }
    }
}

#[cfg(test)]
mod tests;
