//! Shared folders on the local disk.
//!
//! Every path is opened relative to a handle of its share (`cap-std`, `openat2` with
//! `RESOLVE_BENEATH` on Linux), so neither `..` nor a link can lead out of it, also when the
//! folder changes between a check and its use.
//!
//! New content is staged next to its destination and renamed into place once it is on disk.

mod copy;
mod error;
mod local_store;
mod part;
mod shares;
mod staging;
mod upload_files;

pub use crate::local_store::LocalStore;
pub use crate::shares::{Shares, SharesError};
pub use crate::upload_files::UploadFiles;
