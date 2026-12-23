//! Files in the folders the operator shares: who may reach a share, and what a path may name.

pub mod entities;
pub mod repositories;
pub mod services;

pub use crate::domains::files::entities::{
    Access, Caller, Entry, EntryKind, EntryPath, Place, STAGING_PREFIX, Share, ShareName,
};
pub use crate::domains::files::repositories::{
    ByteStream, Copied, Disk, FileStore, OpenFile, Replace,
};
pub use crate::domains::files::services::{FileService, Found, SharedDisk};
