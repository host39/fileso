//! Domain layer: entities, services, repository ports, and shared errors.
//!
//! Add business domains under `src/domains/<name>/` and re-export them here.
//! See `docs/adr/001-domain-driven-design.md` for the layout and workflow.
//!
//! This crate must not depend on HTTP, database, or logging implementations.

pub mod domains;
pub mod ports;
pub mod shared;

// Devices of the owner
pub use crate::domains::devices::{
    Device, DeviceKey, DeviceKind, DeviceName, DeviceRepository, DeviceService,
};
// Files in shared folders
pub use crate::domains::files::{
    Access, ByteStream, Caller, Copied, Disk, Entry, EntryKind, EntryPath, FileService, FileStore,
    Found, OpenFile, Place, Replace, STAGING_PREFIX, Share, ShareName, SharedDisk,
};
// Resumable uploads
pub use crate::domains::uploads::{
    NewUpload, OpenPart, Part, PartStore, Upload, UploadRepository, UploadService, UploadState,
};
// Ports (interfaces implemented by adapters in other crates)
pub use crate::ports::logger::LogLevel;
// Shared errors and types
pub use crate::shared::constants::DEFAULT_PAGE_SIZE;
pub use crate::shared::errors::{BoxError, Context, DomainError, DomainResult};
pub use crate::shared::types::{Environment, PaginatedResult, PaginationOptions};
