//! Channels, `Notify` and an async `Mutex`, with tokio's meanings.

pub mod broadcast;
pub mod mpsc;
mod notify;
pub mod oneshot;
pub mod watch;

pub use notify::Notify;
/// Held across an `.await` (a std one must not be).
pub use smol::lock::{Mutex, MutexGuard};
