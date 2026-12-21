use async_trait::async_trait;
use bytes::Bytes;

use crate::domains::files::{Entry, Place, Replace};
use crate::domains::uploads::entities::Part;
use crate::shared::errors::DomainResult;

/// The file of an unfinished upload, opened at the offset to go on from.
#[async_trait]
pub trait OpenPart: Send {
    async fn write(&mut self, bytes: Bytes) -> DomainResult<()>;

    /// Returns once everything written so far is on disk.
    async fn sync(&mut self) -> DomainResult<()>;
}

/// The files of unfinished uploads. Like [`FileStore`](crate::FileStore) it stays inside the
/// shares and knows nothing about permissions.
#[async_trait]
pub trait PartStore: Send + Sync {
    /// Fails when a file of `size` bytes could not be stored at `target` right now.
    async fn check(&self, target: &Place, size: u64, replace: &Replace) -> DomainResult<()>;

    /// Opens the part and drops everything after `offset`, which may be damaged after a crash.
    /// Fails with `EntityNotFound` when the first `offset` bytes are gone.
    async fn open_part(&self, part: &Part, offset: u64) -> DomainResult<Box<dyn OpenPart>>;

    /// Turns the part into the file at `target`.
    async fn publish(&self, part: &Part, target: &Place, replace: &Replace) -> DomainResult<Entry>;

    /// Deletes the part if it is there.
    async fn discard(&self, part: &Part) -> DomainResult<()>;
}
