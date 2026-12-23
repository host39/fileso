//! Transport contracts: request and response DTOs shared by the API and the web app.
//!
//! - The API serializes these types and documents them in OpenAPI (`utoipa::ToSchema`).
//! - `cargo test -p fileso-contracts` exports TypeScript bindings to `ts/generated/`, which the
//!   Zod schemas in `ts/index.ts` must satisfy. Run `make contracts` after changing a type.
//!
//! JSON fields are camelCase on the wire. This crate must not depend on core, database, or
//! HTTP framework crates.

pub mod connections;
pub mod devices;
pub mod downloads;
pub mod envelopes;
pub mod error;
pub mod files;
pub mod health;
pub mod library;
pub mod server;
pub mod transfers;
pub mod uploads;

pub use crate::connections::{
    ConnectionDto, ConnectionKind, ConnectionRequest, PasswordRequest, SharedFolder, Sharing,
    SharingStatus,
};
pub use crate::devices::{DeviceDto, DeviceKind, RegisterDeviceRequest, RegisteredDevice};
pub use crate::downloads::{DownloadLink, DownloadRequest};
pub use crate::envelopes::{DetailsResponse, ListResponse};
pub use crate::error::ErrorResponse;
pub use crate::files::{
    CopyResult, CreateFolderRequest, DiskDto, EntryDto, EntryType, PlaceDto, SearchResult,
    ShareAccess, ShareDto, TransferRequest,
};
pub use crate::health::{HealthResponse, ReadyResponse};
pub use crate::library::{FoundEntry, Group, GroupSummary, StorageDto};
pub use crate::server::{ServerDto, ServerShareDto};
pub use crate::transfers::{
    LocationDto, SettleTransferRequest, StartTransferRequest, TransferDto, TransferState,
};
pub use crate::uploads::{FinishUploadRequest, UploadDto, UploadProblem, UploadStatus};
