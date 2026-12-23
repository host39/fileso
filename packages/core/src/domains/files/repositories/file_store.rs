use std::io;
use std::ops::Range;
use std::pin::Pin;

use async_trait::async_trait;
use bytes::Bytes;
use futures_core::Stream;

use crate::domains::files::entities::{Entry, Place, ShareName};
use crate::shared::errors::DomainResult;
use crate::shared::types::{PaginatedResult, PaginationOptions};

pub type ByteStream = Pin<Box<dyn Stream<Item = io::Result<Bytes>> + Send>>;

/// What happens to a file that is already at the destination. A folder is never replaced.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Replace {
    Never,
    Always,
    /// Only while the file still has this [`Entry::revision`].
    Revision(String),
}

/// The result of a copy.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Copied {
    pub entry: Entry,
    /// Links and special files inside a copied folder, which are left out.
    pub skipped: u64,
}

/// The disk a share is on.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Disk {
    /// Tells the disks of one store apart.
    pub id: u64,
    /// Bytes.
    pub size: u64,
    pub free: u64,
}

/// A file opened for reading. It keeps showing the content it was opened with, also when the path
/// is replaced meanwhile.
pub trait OpenFile: Send {
    fn entry(&self) -> &Entry;

    fn read(self: Box<Self>, range: Range<u64>) -> ByteStream;
}

/// Files on disk, addressed by share. The implementation keeps every path inside its share and
/// shows a new or replaced file only once it is complete and on disk. It knows nothing about
/// permissions.
#[async_trait]
pub trait FileStore: Send + Sync {
    async fn entry(&self, place: &Place) -> DomainResult<Entry>;

    /// The entries of a folder: folders first, then by name.
    async fn list(
        &self,
        folder: &Place,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Entry>>;

    /// How many entries each folder holds, without hidden ones. `None` where counting is not
    /// possible or would keep the caller waiting.
    async fn count(&self, folders: Vec<Place>) -> Vec<Option<u64>>;

    /// `None` when the store cannot tell.
    async fn disk(&self, share: &ShareName) -> DomainResult<Option<Disk>>;

    async fn open(&self, place: &Place) -> DomainResult<Box<dyn OpenFile>>;

    /// Stores `content` once the stream ends. An error in the stream leaves nothing behind.
    async fn write(
        &self,
        place: &Place,
        content: ByteStream,
        replace: Replace,
    ) -> DomainResult<Entry>;

    async fn create_folder(&self, place: &Place) -> DomainResult<Entry>;

    async fn copy(&self, source: &Place, target: &Place, replace: Replace) -> DomainResult<Copied>;

    async fn rename(&self, source: &Place, target: &Place, replace: Replace)
    -> DomainResult<Entry>;

    /// Deletes a file, a link (not what it points to) or a folder. A folder with content needs
    /// `recursive`.
    async fn delete(&self, place: &Place, recursive: bool) -> DomainResult<()>;
}
