//! Copies between any two devices the phone reaches. They run in the app, not in its page, so
//! they go on while the page is away, and they are saved, so they go on after a restart.
//!
//! `client` speaks the same routes to every device, `work` does one transfer in steps that can
//! be repeated, and `queue` decides what runs, waits, and is tried again.

mod client;
mod queue;
mod record;
mod work;

pub use crate::transfers::client::Client;
pub use crate::transfers::queue::{Activity, Queue};
