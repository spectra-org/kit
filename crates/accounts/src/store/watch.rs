//! Notices when the accounts file changed (another process wrote it): its
//! modification time, length and inode, polled by the caller.

use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct Watch {
    path: PathBuf,
    seen: Option<(i64, i64, u64, u64)>,
}

fn stamp(path: &Path) -> Option<(i64, i64, u64, u64)> {
    let m = std::fs::metadata(path).ok()?;
    Some((m.mtime(), m.mtime_nsec(), m.len(), m.ino()))
}

impl Watch {
    /// Watches `path` from its state now.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let seen = stamp(&path);
        Self { path, seen }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// True once per change (made, written, removed) since the last call.
    pub fn changed(&mut self) -> bool {
        let now = stamp(&self.path);
        let changed = now != self.seen;
        self.seen = now;
        changed
    }

    /// Takes the file as it is now as seen (after writing it oneself).
    pub fn mark(&mut self) {
        self.seen = stamp(&self.path);
    }
}
