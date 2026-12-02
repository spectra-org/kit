//! The async runtime: one facade over the smol family, so crates never
//! name a runtime and it can be swapped here. Names and meanings follow
//! tokio's: `spawn` gives a `JoinHandle` that detaches
//! on drop and yields `Result<T, JoinError>`; `sync` has broadcast (lagging,
//! sync `send`), mpsc, oneshot, watch and `Notify`; `time` has `sleep`,
//! `timeout`, `interval` and an `Instant` that follows the test clock.
//!
//! Tests: `#[spectra_rt::test]` (or `#[spectra_core::rt::test]` in crates on
//! spectra-core; real time) or `#[...::test(paused)]`
//! (virtual time: when nothing can run, the clock jumps to the next timer).

extern crate self as spectra_rt;

mod exec;
mod join;
mod select;
pub mod sync;
pub mod time;
pub mod wakes;

pub use exec::{JoinError, JoinHandle, block_on, spawn, spawn_blocking, yield_now};

/// A boxed, sendable future (trait methods that return one).
pub type BoxFuture<'a, T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;
pub use join::JoinSet;
pub use spectra_macros::test_rt as test;

#[doc(hidden)]
pub use exec::{__poll_fn, __select_start, __test};

/// Async I/O traits and helpers (futures-lite).
pub mod io {
    pub use smol::Async;
    pub use smol::io::*;

    /// `lines.next_line()`: the next line, `None` at the end.
    pub trait NextLine {
        fn next_line(&mut self) -> impl Future<Output = Result<Option<String>>>;
    }

    impl<R: AsyncBufRead + Unpin> NextLine for Lines<R> {
        async fn next_line(&mut self) -> Result<Option<String>> {
            smol::stream::StreamExt::next(self).await.transpose()
        }
    }
}
/// Unix sockets. A `UnixStream` is a cheap handle: clone it to read and
/// write from two tasks.
pub mod net {
    pub use smol::net::unix::*;
}
/// TCP (async-net): the Home Assistant WebSocket and a loopback
/// listener for a browser login.
pub mod tcp {
    pub use smol::net::{TcpListener, TcpStream};
}
/// Child processes (async-process).
pub mod process {
    pub use smol::process::*;
}
/// Files (async-fs).
pub mod fs {
    pub use smol::fs::*;
}
/// Futures and streams (futures-lite).
pub use smol::{future, stream};

#[cfg(test)]
mod tests;
