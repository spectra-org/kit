//! Where a password comes from: a file, a command, else the keyring.

use std::fmt;
use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use spectra_rt::io::AsyncReadExt;

use crate::{SecretError, SecretStore};

/// Why no password: says where it looked, never what it found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PasswordError {
    File(std::io::ErrorKind),
    Command(String),
    Keyring(SecretError),
    /// Nothing configured and nothing in the keyring.
    Missing,
    Empty,
}

impl PasswordError {
    /// The short kind for `state`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::File(_) => "password_file",
            Self::Command(_) => "password_command",
            Self::Keyring(SecretError::Locked) => "keyring_locked",
            Self::Keyring(_) => "keyring",
            Self::Missing | Self::Empty => "no_password",
        }
    }

    /// The keyring is locked: wait for it (`SecretStore::wait_unlocked`)
    /// instead of failing; never a prompt.
    pub fn locked(&self) -> bool {
        matches!(self, Self::Keyring(SecretError::Locked))
    }
}

impl fmt::Display for PasswordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(k) => write!(f, "cannot read password_file ({k})"),
            Self::Command(why) => write!(f, "password_command failed ({why})"),
            Self::Keyring(e) => write!(f, "{e}"),
            Self::Missing => f.write_str(
                "no password yet: sign in on the app's Accounts page, or set password_file or password_command",
            ),
            Self::Empty => f.write_str("the password is empty"),
        }
    }
}

const COMMAND_TIMEOUT: Duration = Duration::from_secs(30);

pub async fn from_file(path: &Path) -> Result<String, PasswordError> {
    spectra_rt::fs::read_to_string(path)
        .await
        .map(|s| s.trim().to_string())
        .map_err(|e| PasswordError::File(e.kind()))
}

/// `sh -c <command>`: its stdout without the trailing newline. stderr is
/// dropped (it could echo the secret into the daemon log).
pub async fn from_command(command: &str) -> Result<String, PasswordError> {
    let mut child = spectra_rt::process::Command::new("sh")
        .arg("-c")
        .arg(command)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .map_err(|e| PasswordError::Command(format!("not started: {}", e.kind())))?;
    let mut out = child.stdout.take().expect("piped");
    let run = async {
        let mut buf = Vec::new();
        out.read_to_end(&mut buf).await.ok();
        (child.status().await, buf)
    };
    let (status, buf) = spectra_rt::time::timeout(COMMAND_TIMEOUT, run)
        .await
        .map_err(|_| PasswordError::Command("timed out".into()))?;
    let status = status.map_err(|e| PasswordError::Command(e.kind().to_string()))?;
    if !status.success() {
        return Err(PasswordError::Command(match status.code() {
            Some(c) => format!("exit status {c}"),
            None => "killed".into(),
        }));
    }
    let s = String::from_utf8_lossy(&buf);
    Ok(s.trim_end_matches(['\n', '\r']).to_string())
}

/// Order: `file`, `command`, the keyring under `key`. Empty is an
/// error. Never prompts: a locked keyring is `Keyring(Locked)`.
pub async fn resolve(
    file: Option<&Path>,
    command: Option<&str>,
    key: &str,
    store: &Arc<dyn SecretStore>,
) -> Result<String, PasswordError> {
    let p = if let Some(f) = file {
        from_file(f).await?
    } else if let Some(c) = command {
        from_command(c).await?
    } else {
        store
            .get(key)
            .await
            .map_err(PasswordError::Keyring)?
            .ok_or(PasswordError::Missing)?
    };
    if p.is_empty() {
        return Err(PasswordError::Empty);
    }
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FakeStore;

    fn store(with: Option<&str>) -> Arc<dyn SecretStore> {
        let s = FakeStore::default();
        if let Some(p) = with {
            s.items.lock().unwrap().insert("k".into(), p.into());
        }
        Arc::new(s)
    }

    #[spectra_rt::test]
    async fn file_then_command_then_keyring() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("pw");
        std::fs::write(&f, "  from-file\n").unwrap();
        let kr = store(Some("kr"));
        assert_eq!(
            resolve(Some(&f), Some("echo c"), "k", &kr).await.unwrap(),
            "from-file"
        );
        assert_eq!(
            resolve(None, Some("printf 'c\\n'"), "k", &kr)
                .await
                .unwrap(),
            "c"
        );
        assert_eq!(resolve(None, None, "k", &kr).await.unwrap(), "kr");
        assert_eq!(
            resolve(None, None, "k", &store(None)).await.unwrap_err(),
            PasswordError::Missing
        );
        assert_eq!(
            resolve(None, None, "other", &kr).await.unwrap_err().kind(),
            "no_password"
        );
    }

    #[spectra_rt::test]
    async fn a_locked_keyring_is_locked_never_a_prompt() {
        let s = Arc::new(FakeStore::locked());
        s.items.lock().unwrap().insert("k".into(), "kr".into());
        let kr: Arc<dyn SecretStore> = s.clone();
        let e = resolve(None, None, "k", &kr).await.unwrap_err();
        assert!(e.locked());
        assert_eq!(e.kind(), "keyring_locked");
        assert_eq!(s.prompts(), 0);
    }
}
