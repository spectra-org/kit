//! For the apps' tests: a private bus (`bus`) and a fake file chooser
//! portal on it (`chooser`). Never the session bus or the real portal.

pub mod bus;
pub mod chooser;

pub use bus::{PrivateBus, private_bus};
pub use chooser::{Answer, Asked, FakePortal};
