//! The accounts kit: accounts live in the app, not in the config.
//!
//! Each app keeps its accounts in `<state>/<app>/accounts.json` ([`store`]),
//! added in the app (or by its CLI login) with their secrets in the keyring.
//! An account declared in the config is optional and wins for the fields it
//! sets, which the app shows locked ([`merge`]). Accounts that only lived in
//! the config are copied into the app once ([`adopt`]). Sign-ins run behind
//! the [`flow::LoginFlow`] port, server checks behind [`check::ConnectionTest`];
//! [`wire`] has the shapes every app's protocol shares.
//!
//! Without the `runtime` feature only the plain parts build: an app's core
//! crate (no runtime, no keyring) can use the model, store, merge and wire.

pub mod adopt;
pub mod merge;
pub mod model;
pub mod shared;
pub mod store;
pub mod wire;

#[cfg(feature = "runtime")]
pub mod check;
#[cfg(feature = "runtime")]
pub mod flow;
#[cfg(feature = "runtime")]
pub mod secret;

pub use adopt::{Adoption, adopt};
pub use merge::merge;
pub use model::{Account, Declared, Fields, Login, SHARED, Source};
pub use shared::{Shared, SharedFile};
pub use store::{Store, Stored};
