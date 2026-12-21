use std::sync::Arc;
use std::time::SystemTime;

use dav_server::davpath::DavPath;
use dav_server::fs::{
    DavDirEntry, DavFile, DavMetaData, FsError, FsFuture, FsResult, FsStream, GuardedFileSystem,
    OpenOptions, ReadDirMeta,
};
use fileso_core::{
    Caller, DomainError, DomainResult, Entry, EntryKind, EntryPath, FileService, PaginationOptions,
    Place, Replace, ShareName,
};
use futures_util::{FutureExt, StreamExt, stream};

const EVERYTHING: PaginationOptions = PaginationOptions {
    limit: u32::MAX,
    offset: 0,
};

/// What a caller may use of the shares, as one tree with a folder per share.
#[derive(Clone)]
pub struct SharesFileSystem {
    files: Arc<FileService>,
}

impl SharesFileSystem {
    pub fn boxed(files: Arc<FileService>) -> Box<Self> {
        Box::new(Self { files })
    }

    async fn describe(&self, caller: Caller, path: &DavPath) -> FsResult<Node> {
        if is_top(path) {
            return Ok(Node::top());
        }
        let entry = self.files.entry(caller, &located(path)?).await;
        entry.map(Node::from).map_err(fs_error)
    }

    async fn children(&self, caller: Caller, path: &DavPath) -> FsResult<Vec<Node>> {
        if is_top(path) {
            let shares = self.files.shares(caller);
            return Ok(shares
                .iter()
                .map(|share| Node::share(&share.name))
                .collect());
        }
        let page = self.files.list(caller, &located(path)?, EVERYTHING).await;
        let entries = page.map_err(fs_error)?.items;
        Ok(entries.into_iter().map(Node::from).collect())
    }

    async fn delete(&self, caller: Caller, path: &DavPath, recursive: bool) -> FsResult<()> {
        let deleted = self.files.delete(caller, &located(path)?, recursive).await;
        deleted.map_err(fs_error)
    }

    async fn copy_all(&self, caller: Caller, from: &DavPath, to: &DavPath) -> FsResult<()> {
        let (source, target) = (located(from)?, located(to)?);
        let copied = self
            .files
            .copy(caller, &source, &target, Replace::Always)
            .await;
        copied.map(drop).map_err(fs_error)
    }

    async fn move_all(&self, caller: Caller, from: &DavPath, to: &DavPath) -> FsResult<()> {
        let (source, target) = (located(from)?, located(to)?);
        let moved = self
            .files
            .rename(caller, &source, &target, Replace::Always)
            .await;
        moved.map(drop).map_err(|error| {
            if error.code() == "WRONG_ENTRY_KIND" {
                // The target is a folder: `dav-server` then deletes it first, as the client asked.
                FsError::NotImplemented
            } else {
                fs_error(error)
            }
        })
    }
}

fn is_top(path: &DavPath) -> bool {
    path.as_bytes() == b"/"
}

/// `/<share>/<path in the share>`
pub fn place(path: &DavPath) -> DomainResult<Place> {
    let text = std::str::from_utf8(path.as_bytes())
        .map_err(|_| DomainError::validation("The path is not UTF-8.").with_field("path"))?;
    let text = text.trim_matches('/');
    let (share, path) = text.split_once('/').unwrap_or((text, ""));
    Ok(Place::new(
        ShareName::parse(share)?,
        EntryPath::parse(path)?,
    ))
}

/// A name that no share or file can have is a file that does not exist.
fn located(path: &DavPath) -> FsResult<Place> {
    place(path).map_err(|_| FsError::NotFound)
}

fn fs_error(error: DomainError) -> FsError {
    match &error {
        DomainError::EntityNotFound { .. } => FsError::NotFound,
        DomainError::Internal { .. } => {
            tracing::error!(error = %error, source = ?std::error::Error::source(&error), "routes.dav.failed");
            FsError::GeneralFailure
        }
        error if matches!(error.code(), "ENTRY_EXISTS" | "FOLDER_NOT_EMPTY") => FsError::Exists,
        error if error.code() == "STORAGE_FULL" => FsError::InsufficientStorage,
        _ => FsError::Forbidden,
    }
}

#[derive(Clone, Debug)]
struct Node {
    name: String,
    is_folder: bool,
    size: u64,
    modified: Option<SystemTime>,
    revision: Option<String>,
}

impl Node {
    fn top() -> Self {
        Self {
            name: String::new(),
            is_folder: true,
            size: 0,
            modified: None,
            revision: None,
        }
    }

    fn share(name: &ShareName) -> Self {
        Self {
            name: name.to_string(),
            ..Self::top()
        }
    }
}

impl From<Entry> for Node {
    fn from(entry: Entry) -> Self {
        Self {
            name: entry.path.name().to_owned(),
            is_folder: entry.kind == EntryKind::Folder,
            size: entry.size,
            modified: entry.modified,
            revision: Some(entry.revision),
        }
    }
}

impl DavMetaData for Node {
    fn len(&self) -> u64 {
        self.size
    }

    fn modified(&self) -> FsResult<SystemTime> {
        self.modified.ok_or(FsError::NotImplemented)
    }

    fn is_dir(&self) -> bool {
        self.is_folder
    }

    /// Links look like what they lead to.
    fn is_symlink(&self) -> bool {
        false
    }

    fn etag(&self) -> Option<String> {
        self.revision.clone()
    }
}

impl DavDirEntry for Node {
    fn name(&self) -> Vec<u8> {
        self.name.clone().into_bytes()
    }

    fn metadata(&'_ self) -> FsFuture<'_, Box<dyn DavMetaData>> {
        let node: Box<dyn DavMetaData> = Box::new(self.clone());
        async { Ok(node) }.boxed()
    }
}

impl GuardedFileSystem<Caller> for SharesFileSystem {
    /// Never called: the routes read and write files themselves.
    fn open<'a>(
        &'a self,
        _path: &'a DavPath,
        _options: OpenOptions,
        _caller: &'a Caller,
    ) -> FsFuture<'a, Box<dyn DavFile>> {
        async { Err(FsError::NotImplemented) }.boxed()
    }

    fn read_dir<'a>(
        &'a self,
        path: &'a DavPath,
        _meta: ReadDirMeta,
        caller: &'a Caller,
    ) -> FsFuture<'a, FsStream<Box<dyn DavDirEntry>>> {
        async {
            let nodes = self.children(*caller, path).await?;
            let entries = nodes
                .into_iter()
                .map(|node| Ok(Box::new(node) as Box<dyn DavDirEntry>));
            Ok(stream::iter(entries).boxed())
        }
        .boxed()
    }

    fn metadata<'a>(
        &'a self,
        path: &'a DavPath,
        caller: &'a Caller,
    ) -> FsFuture<'a, Box<dyn DavMetaData>> {
        async {
            let node = self.describe(*caller, path).await?;
            Ok(Box::new(node) as Box<dyn DavMetaData>)
        }
        .boxed()
    }

    fn symlink_metadata<'a>(
        &'a self,
        path: &'a DavPath,
        caller: &'a Caller,
    ) -> FsFuture<'a, Box<dyn DavMetaData>> {
        self.metadata(path, caller)
    }

    fn create_dir<'a>(&'a self, path: &'a DavPath, caller: &'a Caller) -> FsFuture<'a, ()> {
        async {
            let created = self.files.create_folder(*caller, &located(path)?).await;
            created.map(drop).map_err(fs_error)
        }
        .boxed()
    }

    fn remove_dir<'a>(&'a self, path: &'a DavPath, caller: &'a Caller) -> FsFuture<'a, ()> {
        self.delete(*caller, path, false).boxed()
    }

    fn remove_file<'a>(&'a self, path: &'a DavPath, caller: &'a Caller) -> FsFuture<'a, ()> {
        self.delete(*caller, path, false).boxed()
    }

    fn remove_tree<'a>(&'a self, path: &'a DavPath, caller: &'a Caller) -> FsFuture<'a, ()> {
        self.delete(*caller, path, true).boxed()
    }

    fn rename<'a>(
        &'a self,
        from: &'a DavPath,
        to: &'a DavPath,
        caller: &'a Caller,
    ) -> FsFuture<'a, ()> {
        self.move_all(*caller, from, to).boxed()
    }

    fn rename_replace<'a>(
        &'a self,
        from: &'a DavPath,
        to: &'a DavPath,
        caller: &'a Caller,
    ) -> FsFuture<'a, ()> {
        self.move_all(*caller, from, to).boxed()
    }

    fn copy<'a>(
        &'a self,
        from: &'a DavPath,
        to: &'a DavPath,
        caller: &'a Caller,
    ) -> FsFuture<'a, ()> {
        self.copy_all(*caller, from, to).boxed()
    }

    fn copy_tree<'a>(
        &'a self,
        from: &'a DavPath,
        to: &'a DavPath,
        caller: &'a Caller,
    ) -> FsFuture<'a, ()> {
        self.copy_all(*caller, from, to).boxed()
    }
}
