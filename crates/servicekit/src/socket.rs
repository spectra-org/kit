//! One service per socket: a file lock next to the socket decides; a socket
//! that answers means one runs already.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use spectra_rt::net::{UnixListener, UnixStream};

/// The socket, claimed: the listener and the lock that makes it ours.
/// Dropped: the file goes first, then the lock.
pub struct Bound {
    pub listener: UnixListener,
    release: Option<Release>,
}

/// Gives the socket up (the file first, then the lock), so a new owner
/// never loses its file.
pub struct Release {
    path: PathBuf,
    lock: std::fs::File,
}

impl Release {
    pub fn release(self) {
        let _ = std::fs::remove_file(&self.path);
        // Unlock explicitly: a child forked meanwhile (not yet exec'd) shares
        // the lock's file description, so closing our fd alone would keep it.
        let _ = rustix::fs::flock(&self.lock, rustix::fs::FlockOperation::Unlock);
        drop(self.lock);
    }
}

impl Bound {
    /// The listener and the release, for a service that gives the socket up
    /// at a moment of its own choosing.
    pub fn into_parts(mut self) -> (UnixListener, Release) {
        let r = self.release.take().expect("released once");
        (self.listener.clone(), r)
    }
}

impl Drop for Bound {
    fn drop(&mut self) {
        if let Some(r) = self.release.take() {
            r.release();
        }
    }
}

/// Claims `sock`: `None` when a service answers on it, or holds its lock
/// for longer than `wait` (e.g. one still starting).
pub async fn claim(sock: &Path, wait: Duration) -> std::io::Result<Option<Bound>> {
    use std::os::unix::fs::PermissionsExt;
    if let Some(d) = sock.parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut lock_path = sock.as_os_str().to_owned();
    lock_path.push(".lock");
    let start = Instant::now();
    loop {
        if UnixStream::connect(sock).await.is_ok() {
            return Ok(None);
        }
        let lock = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&lock_path)?;
        if rustix::fs::flock(&lock, rustix::fs::FlockOperation::NonBlockingLockExclusive).is_ok() {
            // Ours: a file left there is a dead service's.
            let _ = std::fs::remove_file(sock);
            let listener = UnixListener::bind(sock)?;
            std::fs::set_permissions(sock, std::fs::Permissions::from_mode(0o600))?;
            return Ok(Some(Bound {
                listener,
                release: Some(Release {
                    path: sock.to_path_buf(),
                    lock,
                }),
            }));
        }
        if start.elapsed() >= wait {
            return Ok(None);
        }
        spectra_rt::time::sleep(Duration::from_millis(100)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[spectra_rt::test]
    async fn one_claim_per_socket_and_the_file_goes_on_drop() {
        let t = tempfile::tempdir().unwrap();
        let s = t.path().join("d/s");
        let b = claim(&s, Duration::ZERO).await.unwrap().expect("first");
        assert!(
            claim(&s, Duration::from_millis(200))
                .await
                .unwrap()
                .is_none()
        );
        drop(b);
        assert!(!s.exists());
        let b = claim(&s, Duration::ZERO)
            .await
            .unwrap()
            .expect("free again");
        let (_l, r) = b.into_parts();
        assert!(s.exists(), "into_parts keeps the socket");
        r.release();
        assert!(!s.exists());
    }
}
