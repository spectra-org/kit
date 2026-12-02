//! A client's connection to a service: JSON lines both ways.

use std::path::Path;
use std::time::Duration;

use anyhow::{Context, bail};
use serde::Serialize;
use serde::de::DeserializeOwned;
use spectra_rt::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines, NextLine};
use spectra_rt::net::UnixStream;

use crate::wire::line;

pub struct Link {
    pub lines: Lines<BufReader<UnixStream>>,
    pub w: UnixStream,
}

impl Link {
    pub async fn connect(sock: &Path) -> std::io::Result<Link> {
        let s = UnixStream::connect(sock).await?;
        Ok(Link {
            lines: BufReader::new(s.clone()).lines(),
            w: s,
        })
    }

    pub async fn send<T: Serialize>(&mut self, m: &T) -> anyhow::Result<()> {
        self.w.write_all(line(m).as_bytes()).await?;
        Ok(())
    }

    /// The first message `pick` takes; lines it can't read are skipped. An
    /// error once the service closed.
    pub async fn until<T: DeserializeOwned, R>(
        &mut self,
        mut pick: impl FnMut(T) -> Option<R>,
    ) -> anyhow::Result<R> {
        loop {
            let l = self
                .lines
                .next_line()
                .await?
                .context("the service closed")?;
            if let Ok(m) = serde_json::from_str(&l)
                && let Some(r) = pick(m)
            {
                return Ok(r);
            }
        }
    }

    /// As [`Link::until`] within `limit`; `None` on the end, an error or the time.
    pub async fn within<T: DeserializeOwned, R>(
        &mut self,
        limit: Duration,
        pick: impl FnMut(T) -> Option<R>,
    ) -> Option<R> {
        spectra_rt::time::timeout(limit, self.until(pick))
            .await
            .ok()
            .and_then(Result::ok)
    }
}

/// The running service on `sock`, else one `start` starts (waited for up to 5 s).
pub async fn connect_or_start(
    sock: &Path,
    start: impl FnOnce() -> anyhow::Result<()>,
) -> anyhow::Result<Link> {
    if let Ok(l) = Link::connect(sock).await {
        return Ok(l);
    }
    start()?;
    for _ in 0..50 {
        spectra_rt::time::sleep(Duration::from_millis(100)).await;
        if let Ok(l) = Link::connect(sock).await {
            return Ok(l);
        }
    }
    bail!("the service did not start (see service.log in the state dir)")
}

#[cfg(test)]
mod tests {
    use super::*;
    use spectra_rt::net::UnixListener;

    #[spectra_rt::test]
    async fn sends_lines_and_picks_replies() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join("s");
        let ln = UnixListener::bind(&p).unwrap();
        let server = spectra_rt::spawn(async move {
            let (s, _) = ln.accept().await.unwrap();
            let mut lines = BufReader::new(s.clone()).lines();
            let got = lines.next_line().await.unwrap().unwrap();
            let mut w = s;
            w.write_all(b"junk\n{\"n\":1}\n{\"n\":2}\n").await.unwrap();
            got
        });
        let mut l = connect_or_start(&p, || bail!("not started")).await.unwrap();
        l.send(&serde_json::json!({"type": "quit"})).await.unwrap();
        let two: u64 = l
            .until(|v: serde_json::Value| v["n"].as_u64().filter(|n| *n == 2))
            .await
            .unwrap();
        assert_eq!(two, 2);
        assert_eq!(server.await.unwrap(), r#"{"type":"quit"}"#);
        let none: Option<()> = l
            .within(Duration::from_millis(50), |_: serde_json::Value| Some(()))
            .await;
        assert_eq!(none, None, "closed");
    }
}
