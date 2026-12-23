use std::collections::BTreeMap;
use std::io::{self, SeekFrom};
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use cap_std::ambient_authority;
use cap_std::fs::{Dir, Metadata, MetadataExt, OpenOptions, OpenOptionsExt};
use fileso_core::{
    ByteStream, Copied, Disk, DomainError, DomainResult, Entry, EntryKind, EntryPath, FileStore,
    OpenFile, PaginatedResult, PaginationOptions, Place, Replace, ShareName,
};
use futures_util::{StreamExt, TryFutureExt};
use rustix::fs::{OFlags, fstatvfs, syncfs};
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};
use tokio_util::io::ReaderStream;

use crate::copy::{copy_file, copy_folder, has_links, is_staging};
use crate::error::{disk_error, wrong_kind};
use crate::staging::{OTHER_DISK, Staged, put, sync_folder};

/// Bytes read from disk at a time.
const READ_SIZE: usize = 128 * 1024;

/// Counting what is in folders stops here: a disk that is slow or asleep must not hold up a list.
const COUNT_BUDGET: Duration = Duration::from_millis(300);

/// The shared folders of this machine.
#[derive(Clone)]
pub struct LocalStore {
    roots: Arc<BTreeMap<ShareName, PathBuf>>,
}

impl LocalStore {
    pub fn new(roots: BTreeMap<ShareName, PathBuf>) -> Self {
        Self {
            roots: Arc::new(roots),
        }
    }

    /// The shares whose folder cannot be opened right now, for example because a disk is not
    /// mounted.
    pub fn unavailable(&self) -> Vec<ShareName> {
        self.roots
            .keys()
            .filter(|share| self.root(share).is_err())
            .cloned()
            .collect()
    }

    /// Opened for each operation, so a disk that is mounted later is found.
    fn root(&self, share: &ShareName) -> DomainResult<Dir> {
        let path = self
            .roots
            .get(share)
            .ok_or_else(|| DomainError::not_found("Share", share.as_str()))?;
        Dir::open_ambient_dir(path, ambient_authority()).map_err(|error| {
            tracing::error!(share = %share, error = %error, "storage.share.unavailable");
            DomainError::business_rule(
                format!("The folder of the share '{share}' is not available."),
                "SHARE_UNAVAILABLE",
            )
        })
    }

    pub(crate) fn folder(&self, place: &Place) -> DomainResult<Dir> {
        let root = self.root(&place.share)?;
        if place.path.is_root() {
            return Ok(root);
        }
        root.open_dir(place.path.as_str())
            .map_err(|error| disk_error(error, place))
    }

    pub(crate) fn parent(&self, place: &Place) -> DomainResult<Dir> {
        self.folder(&Place::new(place.share.clone(), place.path.parent()))
    }

    pub(crate) fn read_entry(&self, place: &Place) -> DomainResult<Entry> {
        let root = self.root(&place.share)?;
        if place.path.is_root() {
            let metadata = root
                .dir_metadata()
                .map_err(|error| disk_error(error, place))?;
            return Ok(describe(EntryPath::root(), &metadata));
        }
        inspect(&root, place.path.as_str(), place.path.clone())
            .map_err(|error| disk_error(error, place))
    }

    fn read_folder(
        &self,
        place: &Place,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Entry>> {
        let folder = self.folder(place)?;
        let mut names = Vec::new();
        for entry in folder.entries().map_err(|error| disk_error(error, place))? {
            let entry = entry.map_err(|error| disk_error(error, place))?;
            let name = entry.file_name();
            if is_staging(&name) {
                continue;
            }
            let Ok(name) = name.into_string() else {
                tracing::warn!(share = %place.share, "storage.name.not-utf8");
                continue;
            };
            let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
            names.push((!is_folder, name.to_lowercase(), name));
        }
        names.sort_unstable();

        let total = names.len() as u64;
        let mut items = Vec::new();
        for (_, _, name) in names
            .into_iter()
            .skip(page.offset as usize)
            .take(page.limit as usize)
        {
            match inspect(&folder, &name, place.path.child(&name)?) {
                Ok(entry) => items.push(entry),
                // Deleted since the folder was read.
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(disk_error(error, place)),
            }
        }
        Ok(PaginatedResult { items, total })
    }

    fn count_folder(&self, place: &Place, until: Instant) -> Option<u64> {
        let mut count = 0;
        for entry in self.folder(place).ok()?.entries().ok()? {
            if Instant::now() > until {
                return None;
            }
            if !entry.ok()?.file_name().as_encoded_bytes().starts_with(b".") {
                count += 1;
            }
        }
        Some(count)
    }

    fn read_disk(&self, share: &ShareName) -> DomainResult<Disk> {
        let root = self.root(share)?;
        let failed = |error| DomainError::internal("storage.disk.failed", error);
        let id = root.dir_metadata().map_err(failed)?.dev();
        let usage = fstatvfs(&root).map_err(|error| failed(error.into()))?;
        Ok(Disk {
            id,
            size: usage.f_blocks.saturating_mul(usage.f_frsize),
            free: usage.f_bavail.saturating_mul(usage.f_frsize),
        })
    }

    fn open_file(&self, place: &Place) -> DomainResult<LocalFile> {
        if place.path.is_root() {
            return Err(wrong_kind(place, "file"));
        }
        let parent = self.parent(place)?;
        // Without `NONBLOCK`, opening a named pipe waits for a writer.
        let nonblocking = i32::try_from(OFlags::NONBLOCK.bits()).unwrap_or_default();
        let file = parent
            .open_with(
                place.path.name(),
                OpenOptions::new().read(true).custom_flags(nonblocking),
            )
            .map_err(|error| disk_error(error, place))?;
        let metadata = file.metadata().map_err(|error| disk_error(error, place))?;
        if !metadata.is_file() {
            return Err(wrong_kind(place, "file"));
        }
        Ok(LocalFile {
            entry: describe(place.path.clone(), &metadata),
            file: file.into_std(),
        })
    }

    fn copy_entry(
        &self,
        source: &Place,
        target: &Place,
        replace: &Replace,
    ) -> DomainResult<Copied> {
        let entry = self.read_entry(source)?;
        let staged = Staged::new(self.parent(target)?);
        let from_source = |error| disk_error(error, source);
        let from_target = |error| disk_error(error, target);

        let skipped = match entry.kind {
            EntryKind::Folder => {
                let folder = staged.create_folder().map_err(from_target)?;
                let skipped = copy_folder(&self.folder(source)?, &folder).map_err(from_source)?;
                let handle = folder.open(".").map_err(from_target)?;
                syncfs(handle).map_err(|error| from_target(error.into()))?;
                skipped
            }
            EntryKind::File => {
                let input = self.open_file(source)?.file;
                let output = staged.create_file().map_err(from_target)?;
                let written = output.try_clone().map_err(from_target)?;
                copy_file(cap_std::fs::File::from_std(input), output).map_err(from_source)?;
                written.sync_all().map_err(from_target)?;
                0
            }
            EntryKind::Other => return Err(wrong_kind(source, "file or folder")),
        };
        staged.publish(target, replace)?;
        Ok(Copied {
            entry: self.read_entry(target)?,
            skipped,
        })
    }

    fn rename_entry(
        &self,
        source: &Place,
        target: &Place,
        replace: &Replace,
    ) -> DomainResult<Entry> {
        let (from, into) = (self.parent(source)?, self.parent(target)?);
        let renamed = put(
            (&from, source.path.name()),
            (&into, target.path.name()),
            target,
            replace,
        );
        match renamed {
            Ok(()) => {
                for folder in [&into, &from] {
                    sync_folder(folder).map_err(|error| disk_error(error, target))?;
                }
            }
            Err(error) if error.code() == OTHER_DISK => {
                self.move_across(source, target, replace)?;
            }
            // The rename reports a missing source under the name of the target.
            Err(DomainError::EntityNotFound { .. }) => {
                return Err(DomainError::not_found("Entry", source.path.as_str()));
            }
            Err(error) => return Err(error),
        }
        self.read_entry(target)
    }

    /// Copies, then deletes the source. Refused when the copy would be incomplete.
    fn move_across(&self, source: &Place, target: &Place, replace: &Replace) -> DomainResult<()> {
        let incomplete = match self.read_entry(source)?.kind {
            EntryKind::Folder => {
                has_links(&self.folder(source)?).map_err(|error| disk_error(error, source))?
            }
            EntryKind::File => false,
            EntryKind::Other => true,
        };
        if incomplete {
            return Err(DomainError::business_rule(
                "Links and special files cannot move to another disk. Copy the files instead.",
                "MOVE_NOT_POSSIBLE",
            ));
        }
        self.copy_entry(source, target, replace)?;
        self.delete_entry(source, true)
    }

    fn delete_entry(&self, place: &Place, recursive: bool) -> DomainResult<()> {
        let parent = self.parent(place)?;
        let name = place.path.name();
        let removed = parent.symlink_metadata(name).and_then(|metadata| {
            if !metadata.is_dir() {
                parent.remove_file(name)
            } else if recursive {
                parent.remove_dir_all(name)
            } else {
                parent.remove_dir(name)
            }
        });
        removed.map_err(|error| disk_error(error, place))
    }
}

#[async_trait]
impl FileStore for LocalStore {
    async fn entry(&self, place: &Place) -> DomainResult<Entry> {
        let (store, place) = (self.clone(), place.clone());
        blocking(move || store.read_entry(&place)).await
    }

    async fn list(
        &self,
        folder: &Place,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Entry>> {
        let (store, folder) = (self.clone(), folder.clone());
        blocking(move || store.read_folder(&folder, page)).await
    }

    async fn count(&self, folders: Vec<Place>) -> Vec<Option<u64>> {
        let store = self.clone();
        let unknown = vec![None; folders.len()];
        let counted = blocking(move || {
            let until = Instant::now() + COUNT_BUDGET;
            let count = |folder| store.count_folder(folder, until);
            Ok(folders.iter().map(count).collect())
        });
        counted.await.unwrap_or(unknown)
    }

    async fn disk(&self, share: &ShareName) -> DomainResult<Option<Disk>> {
        let (store, share) = (self.clone(), share.clone());
        blocking(move || store.read_disk(&share).map(Some)).await
    }

    async fn open(&self, place: &Place) -> DomainResult<Box<dyn OpenFile>> {
        let (store, place) = (self.clone(), place.clone());
        blocking(move || {
            let file = store.open_file(&place)?;
            Ok(Box::new(file) as Box<dyn OpenFile>)
        })
        .await
    }

    async fn write(
        &self,
        place: &Place,
        mut content: ByteStream,
        replace: Replace,
    ) -> DomainResult<Entry> {
        let (store, target) = (self.clone(), place.clone());
        let (staged, file) = blocking(move || {
            let staged = Staged::new(store.parent(&target)?);
            let file = staged
                .create_file()
                .map_err(|error| disk_error(error, &target))?;
            Ok((staged, file))
        })
        .await?;

        let mut file = tokio::fs::File::from_std(file.into_std());
        let written = async {
            while let Some(chunk) = content.next().await {
                file.write_all(&chunk?).await?;
            }
            file.sync_all().await
        };
        written.await.map_err(|error| disk_error(error, place))?;

        let (store, target) = (self.clone(), place.clone());
        blocking(move || {
            staged.publish(&target, &replace)?;
            store.read_entry(&target)
        })
        .await
    }

    async fn create_folder(&self, place: &Place) -> DomainResult<Entry> {
        let (store, place) = (self.clone(), place.clone());
        blocking(move || {
            store
                .parent(&place)?
                .create_dir(place.path.name())
                .map_err(|error| disk_error(error, &place))?;
            store.read_entry(&place)
        })
        .await
    }

    async fn copy(&self, source: &Place, target: &Place, replace: Replace) -> DomainResult<Copied> {
        let (store, source, target) = (self.clone(), source.clone(), target.clone());
        blocking(move || store.copy_entry(&source, &target, &replace)).await
    }

    async fn rename(
        &self,
        source: &Place,
        target: &Place,
        replace: Replace,
    ) -> DomainResult<Entry> {
        let (store, source, target) = (self.clone(), source.clone(), target.clone());
        blocking(move || store.rename_entry(&source, &target, &replace)).await
    }

    async fn delete(&self, place: &Place, recursive: bool) -> DomainResult<()> {
        let (store, place) = (self.clone(), place.clone());
        blocking(move || store.delete_entry(&place, recursive)).await
    }
}

struct LocalFile {
    entry: Entry,
    file: std::fs::File,
}

impl OpenFile for LocalFile {
    fn entry(&self) -> &Entry {
        &self.entry
    }

    fn read(self: Box<Self>, range: Range<u64>) -> ByteStream {
        let mut file = tokio::fs::File::from_std(self.file);
        let length = range.end.saturating_sub(range.start);
        let opened = async move {
            file.seek(SeekFrom::Start(range.start)).await?;
            Ok(ReaderStream::with_capacity(file.take(length), READ_SIZE))
        };
        Box::pin(opened.try_flatten_stream())
    }
}

/// File system calls wait for the disk, so they run on the blocking pool.
pub async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> DomainResult<T> + Send + 'static,
) -> DomainResult<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| DomainError::internal("storage.task.failed", error))?
}

/// What `name` in `folder` is. A link counts as what it points to while that is in the share.
fn inspect(folder: &Dir, name: &str, path: EntryPath) -> io::Result<Entry> {
    let own = folder.symlink_metadata(name)?;
    let is_link = own.is_symlink();
    let metadata = if is_link {
        folder.metadata(name).unwrap_or(own)
    } else {
        own
    };
    Ok(Entry {
        is_link,
        ..describe(path, &metadata)
    })
}

fn describe(path: EntryPath, metadata: &Metadata) -> Entry {
    let kind = if metadata.is_dir() {
        EntryKind::Folder
    } else if metadata.is_file() {
        EntryKind::File
    } else {
        EntryKind::Other
    };
    Entry {
        path,
        kind,
        is_link: false,
        size: if kind == EntryKind::File {
            metadata.len()
        } else {
            0
        },
        modified: metadata.modified().ok().map(|time| time.into_std()),
        revision: revision(metadata),
    }
}

pub fn revision(metadata: &Metadata) -> String {
    format!(
        "{:x}-{:x}-{:x}{:08x}",
        metadata.ino(),
        metadata.len(),
        metadata.mtime(),
        metadata.mtime_nsec()
    )
}

#[cfg(test)]
mod tests;
