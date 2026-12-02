//! Config hot reload: which file counts and its identity are looked at on
//! every tick; a change counts once it held for a tick (editors that write
//! in steps, a re-pointed Nix store link).

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::config::Source;

/// What a file is now: inode, size, change time (of the link and of what it
/// points to). `None`: missing.
type Mark = Option<(u64, u64, Option<SystemTime>, Option<SystemTime>)>;

fn mark(p: &Path) -> Mark {
    use std::os::unix::fs::MetadataExt;
    let m = std::fs::metadata(p).ok()?;
    let l = std::fs::symlink_metadata(p)
        .ok()
        .and_then(|l| l.modified().ok());
    Some((m.ino(), m.len(), m.modified().ok(), l))
}

pub struct Watch {
    seen: (Source, Mark, Mark),
    pending: bool,
    /// Another file whose change counts as a config change.
    extra: Option<PathBuf>,
}

impl Watch {
    pub fn new(src: Source, extra: Option<PathBuf>) -> Self {
        let m = src.path().and_then(mark);
        let e = extra.as_deref().and_then(mark);
        Self {
            seen: (src, m, e),
            pending: false,
            extra,
        }
    }

    /// One tick with the source as it is now: `Some` once a change held.
    pub fn tick(&mut self, src: Source) -> Option<Source> {
        let m = src.path().and_then(mark);
        let e = self.extra.as_deref().and_then(mark);
        let now = (src, m, e);
        if now != self.seen {
            self.seen = now;
            self.pending = true;
            return None;
        }
        if self.pending {
            self.pending = false;
            return Some(self.seen.0.clone());
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_counts_once_it_held_for_a_tick() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("home.toml");
        std::fs::write(&p, "a = 1\n").unwrap();
        let src = Source::App(p.clone());
        let mut w = Watch::new(src.clone(), None);
        assert_eq!(w.tick(src.clone()), None);
        std::fs::write(&p, "a = 22\n").unwrap();
        assert_eq!(w.tick(src.clone()), None, "first sight: wait a tick");
        assert_eq!(w.tick(src.clone()), Some(src.clone()));
        assert_eq!(w.tick(src.clone()), None);
        assert_eq!(w.tick(Source::Default), None);
        assert_eq!(w.tick(Source::Default), Some(Source::Default));
    }

    #[test]
    fn the_extra_file_counts_too() {
        let t = tempfile::tempdir().unwrap();
        let extra = t.path().join("accounts.json");
        let mut w = Watch::new(Source::Default, Some(extra.clone()));
        assert_eq!(w.tick(Source::Default), None);
        std::fs::write(&extra, "{}").unwrap();
        assert_eq!(w.tick(Source::Default), None);
        assert_eq!(w.tick(Source::Default), Some(Source::Default));
    }
}
