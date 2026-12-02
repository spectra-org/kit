//! The plumbing every app service (music, calendar, home, vault) shares. An app
//! describes itself once as an [`App`]; its core crate wraps these with its
//! own names.

pub mod app;
pub mod backoff;
pub mod config;
pub mod env;
pub mod fsutil;
pub mod installed;
pub mod launch;
pub mod paths;
pub mod prompt;
pub mod watch;
pub mod wire;

#[cfg(feature = "runtime")]
pub mod link;
#[cfg(feature = "runtime")]
pub mod signal;
#[cfg(feature = "runtime")]
pub mod socket;

pub use app::App;
pub use env::Env;
