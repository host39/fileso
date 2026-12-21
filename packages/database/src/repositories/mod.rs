//! `sqlx` implementations of the repository traits (ports) defined in `fileso-core`.
//!
//! One module per aggregate, re-exported here. Map driver errors with
//! `DomainError::internal("database.<area>.<operation>.failed", error)`.

mod sqlx_device_repository;
mod sqlx_upload_repository;
#[cfg(test)]
mod testing;
mod time;

pub use crate::repositories::sqlx_device_repository::SqlxDeviceRepository;
pub use crate::repositories::sqlx_upload_repository::SqlxUploadRepository;
