//! `sqlx` implementations of the repository traits (ports) defined in `fileso-core`.
//!
//! One module per aggregate, re-exported here. Map driver errors with
//! `DomainError::internal("database.<area>.<operation>.failed", error)`.

mod sqlx_upload_repository;

pub use crate::repositories::sqlx_upload_repository::SqlxUploadRepository;
