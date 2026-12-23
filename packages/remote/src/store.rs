use std::ops::Range;
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use async_trait::async_trait;
use bytes::Bytes;
use fileso_core::{
    ByteStream, Copied, Disk, DomainError, DomainResult, Entry, EntryKind, EntryPath, FileStore,
    OpenFile, OpenPart, PaginatedResult, PaginationOptions, Part, PartStore, Place, Replace,
    STAGING_PREFIX, ShareName,
};
use futures_util::{StreamExt, stream};
use uuid::Uuid;

use crate::failure::Failure;
use crate::remote::{Content, Node, NodeKind, Outcome, Remote, Writer};

/// Files that go to a server in one piece. Not [`STAGING_PREFIX`]: the server may be a Fileso
/// itself, which refuses that name.
const WHOLE_PREFIX: &str = ".fileso-put-";
/// Links resolved at once.
const AT_ONCE: usize = 8;

/// The files of one connection. It has a single share, so only paths matter.
#[derive(Clone)]
pub struct RemoteStore {
    remote: Arc<dyn Remote>,
}

impl RemoteStore {
    pub fn new(remote: Arc<dyn Remote>) -> Self {
        Self { remote }
    }

    async fn find(&self, path: &EntryPath) -> Outcome<Option<Node>> {
        match self.remote.stat(path.as_str()).await {
            Ok(node) => Ok(Some(node)),
            Err(Failure::NotFound) => Ok(None),
            Err(failure) => Err(failure),
        }
    }

    async fn read_entry(&self, place: &Place) -> DomainResult<Entry> {
        let node = self.remote.stat(place.path.as_str()).await;
        node.map(|node| describe(place.path.clone(), &node))
            .map_err(|failure| failure.about(place))
    }

    /// Whether `target` may be written. Most servers cannot decide and act in one step, so a
    /// file that appears right after this is not noticed.
    async fn admit(&self, target: &Place, replace: &Replace) -> DomainResult<()> {
        let current = self.find(&target.path).await;
        let current = current.map_err(|failure| failure.about(target))?;
        let refused = match (&current, replace) {
            (Some(_), Replace::Never) => Failure::Exists,
            (Some(node), _) if node.kind == NodeKind::Folder => Failure::WrongKind("file"),
            (current, Replace::Revision(expected))
                if current.as_ref().map(revision).as_ref() != Some(expected) =>
            {
                return Err(DomainError::business_rule(
                    format!("'{}' has changed since you last read it.", target.path),
                    "ENTRY_CHANGED",
                ));
            }
            _ => return Ok(()),
        };
        Err(refused.about(target))
    }

    async fn put(&self, staged: &str, target: &Place, replace: &Replace) -> DomainResult<Entry> {
        self.admit(target, replace).await?;
        let path = target.path.as_str();
        let renamed = if *replace == Replace::Never {
            self.remote.rename(staged, path, false).await
        } else {
            self.replace(staged, &target.path).await
        };
        renamed.map_err(|failure| failure.about(target))?;
        self.read_entry(target).await
    }

    /// Some servers only rename to a free name. There the old file steps aside, and comes back
    /// when the new one cannot take its place.
    async fn replace(&self, source: &str, target: &EntryPath) -> Outcome<()> {
        let path = target.as_str();
        let refused = match self.remote.rename(source, path, true).await {
            Err(failure @ (Failure::Refused(_) | Failure::Exists)) => failure,
            result => return result,
        };
        let aside = beside(target, &format!("{WHOLE_PREFIX}{}", Uuid::new_v4()));
        if self.remote.rename(path, &aside, false).await.is_err() {
            return Err(refused);
        }
        let renamed = self.remote.rename(source, path, false).await;
        let cleaned = match renamed {
            Ok(()) => self.remote.remove_file(&aside).await,
            Err(_) => self.remote.rename(&aside, path, false).await,
        };
        if let Err(failure) = cleaned {
            tracing::warn!(error = %failure, aside, "remote.replace.cleanup.failed");
        }
        renamed
    }

    async fn store(&self, staged: &str, mut content: ByteStream) -> Outcome<()> {
        let mut writer = self.remote.write(staged, 0).await?;
        let mut size = 0;
        while let Some(bytes) = content.next().await {
            let bytes = bytes.map_err(Failure::lost)?;
            size += bytes.len() as u64;
            writer.write(bytes).await?;
        }
        writer.finish().await?;
        let stored = self.remote.stat(staged).await?.size;
        if stored == size {
            Ok(())
        } else {
            Err(Failure::Refused(format!(
                "It kept {stored} of {size} bytes."
            )))
        }
    }

    /// Deletes a folder and what is in it, the deepest first.
    async fn clear(&self, folder: &str) -> Outcome<()> {
        let mut folders = vec![folder.to_owned()];
        let mut emptied = Vec::new();
        while let Some(folder) = folders.pop() {
            for node in self.remote.list(&folder).await? {
                let path = format!("{folder}/{}", node.name);
                if node.kind == NodeKind::Folder {
                    folders.push(path);
                } else {
                    self.remote.remove_file(&path).await?;
                }
            }
            emptied.push(folder);
        }
        for folder in emptied.iter().rev() {
            self.remote.remove_folder(folder).await?;
        }
        Ok(())
    }
}

fn describe(path: EntryPath, node: &Node) -> Entry {
    let kind = match node.kind {
        NodeKind::File => EntryKind::File,
        NodeKind::Folder => EntryKind::Folder,
        NodeKind::Link | NodeKind::Other => EntryKind::Other,
    };
    Entry {
        path,
        kind,
        is_link: node.kind == NodeKind::Link,
        size: if kind == EntryKind::File {
            node.size
        } else {
            0
        },
        modified: node.modified,
        revision: revision(node),
    }
}

fn revision(node: &Node) -> String {
    let since = node
        .modified
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .unwrap_or_default();
    let tag: String = node.tag.iter().flat_map(|tag| tag.chars()).collect();
    let tag = tag.replace(|symbol: char| !symbol.is_ascii_alphanumeric(), "");
    format!("{:x}-{:x}{tag}", since.as_nanos(), node.size)
}

fn is_staging(name: &str) -> bool {
    name.starts_with(STAGING_PREFIX) || name.starts_with(WHOLE_PREFIX)
}

fn beside(path: &EntryPath, name: &str) -> String {
    within_folder(&path.parent(), name)
}

fn within_folder(folder: &EntryPath, name: &str) -> String {
    if folder.is_root() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

fn part_name(part: &Part) -> String {
    within_folder(&part.folder.path, &format!("{STAGING_PREFIX}{}", part.id))
}

struct RemoteFile {
    entry: Entry,
    content: Box<dyn Content>,
}

impl OpenFile for RemoteFile {
    fn entry(&self) -> &Entry {
        &self.entry
    }

    fn read(self: Box<Self>, range: Range<u64>) -> ByteStream {
        self.content.read(range)
    }
}

#[async_trait]
impl FileStore for RemoteStore {
    async fn entry(&self, place: &Place) -> DomainResult<Entry> {
        self.read_entry(place).await
    }

    async fn list(
        &self,
        folder: &Place,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Entry>> {
        let nodes = self.remote.list(folder.path.as_str()).await;
        let nodes = nodes.map_err(|failure| failure.about(folder))?;
        // A name that no path can hold cannot be shown either.
        let named = nodes.into_iter().filter(|node| !is_staging(&node.name));
        let mut entries: Vec<(EntryPath, Node)> = named
            .filter_map(|node| Some((folder.path.child(&node.name).ok()?, node)))
            .filter(|(path, node)| path.name() == node.name)
            .collect();
        entries.sort_by_cached_key(|(_, node)| {
            let after = node.kind != NodeKind::Folder;
            (after, node.name.to_lowercase(), node.name.clone())
        });
        let total = entries.len() as u64;
        let wanted = entries
            .into_iter()
            .skip(page.offset as usize)
            .take(page.limit as usize);
        let items = stream::iter(wanted)
            .map(async |(path, node)| {
                let target = match node.kind {
                    NodeKind::Link => self.remote.stat(path.as_str()).await.ok(),
                    _ => None,
                };
                Entry {
                    is_link: node.kind == NodeKind::Link,
                    ..describe(path, target.as_ref().unwrap_or(&node))
                }
            })
            .buffered(AT_ONCE)
            .collect()
            .await;
        Ok(PaginatedResult { items, total })
    }

    /// Each folder would be a question to the server.
    async fn count(&self, folders: Vec<Place>) -> Vec<Option<u64>> {
        vec![None; folders.len()]
    }

    /// Few servers tell.
    async fn disk(&self, _share: &ShareName) -> DomainResult<Option<Disk>> {
        Ok(None)
    }

    async fn open(&self, place: &Place) -> DomainResult<Box<dyn OpenFile>> {
        let opened = self.remote.open(place.path.as_str()).await;
        let (node, content) = opened.map_err(|failure| failure.about(place))?;
        Ok(Box::new(RemoteFile {
            entry: describe(place.path.clone(), &node),
            content,
        }))
    }

    async fn write(
        &self,
        place: &Place,
        content: ByteStream,
        replace: Replace,
    ) -> DomainResult<Entry> {
        self.admit(place, &replace).await?;
        let staged = beside(&place.path, &format!("{WHOLE_PREFIX}{}", Uuid::new_v4()));
        let stored = match self.store(&staged, content).await {
            Ok(()) => self.put(&staged, place, &replace).await,
            Err(failure) => Err(failure.about(place)),
        };
        if stored.is_err()
            && let Err(failure) = self.remote.remove_file(&staged).await
        {
            tracing::warn!(error = %failure, "remote.staging.cleanup.failed");
        }
        stored
    }

    async fn create_folder(&self, place: &Place) -> DomainResult<Entry> {
        let created = self.remote.create_folder(place.path.as_str()).await;
        if let Err(failure) = created {
            // Not every server tells why.
            let exists = matches!(failure, Failure::Refused(_))
                && matches!(self.find(&place.path).await, Ok(Some(_)));
            let failure = if exists { Failure::Exists } else { failure };
            return Err(failure.about(place));
        }
        self.read_entry(place).await
    }

    async fn copy(&self, source: &Place, target: &Place, replace: Replace) -> DomainResult<Copied> {
        self.admit(target, &replace).await?;
        let replaces = replace != Replace::Never;
        let (from, into) = (source.path.as_str(), target.path.as_str());
        match self.remote.copy(from, into, replaces).await {
            Ok(()) => Ok(Copied {
                entry: self.read_entry(target).await?,
                skipped: 0,
            }),
            Err(Failure::Unsupported) => Err(DomainError::business_rule(
                "This server cannot copy on its own.",
                "COPY_NOT_SUPPORTED",
            )),
            Err(failure) => Err(failure.about(source)),
        }
    }

    async fn rename(
        &self,
        source: &Place,
        target: &Place,
        replace: Replace,
    ) -> DomainResult<Entry> {
        // Some servers report a missing source as anything but that.
        self.read_entry(source).await?;
        self.put(source.path.as_str(), target, &replace).await
    }

    async fn delete(&self, place: &Place, recursive: bool) -> DomainResult<()> {
        let path = place.path.as_str();
        let parent = self.remote.list(place.path.parent().as_str()).await;
        let nodes = parent.map_err(|failure| failure.about(place))?;
        // From the list, because only that tells a link from what it leads to.
        let node = nodes.iter().find(|node| node.name == place.path.name());
        let deleted = match node.map(|node| node.kind) {
            None => Err(Failure::NotFound),
            Some(NodeKind::Folder) if recursive => self.clear(path).await,
            Some(NodeKind::Folder) => match self.remote.remove_folder(path).await {
                Err(Failure::Refused(reason)) => match self.remote.list(path).await {
                    Ok(nodes) if !nodes.is_empty() => Err(Failure::NotEmpty),
                    _ => Err(Failure::Refused(reason)),
                },
                result => result,
            },
            Some(_) => self.remote.remove_file(path).await,
        };
        deleted.map_err(|failure| failure.about(place))
    }
}

struct RemotePart {
    writer: Box<dyn Writer>,
    folder: Place,
}

#[async_trait]
impl OpenPart for RemotePart {
    async fn write(&mut self, bytes: Bytes) -> DomainResult<()> {
        let written = self.writer.write(bytes).await;
        written.map_err(|failure| failure.about(&self.folder))
    }

    async fn sync(&mut self) -> DomainResult<()> {
        let synced = self.writer.sync().await;
        synced.map_err(|failure| failure.about(&self.folder))
    }
}

#[async_trait]
impl PartStore for RemoteStore {
    async fn check(&self, target: &Place, size: u64, replace: &Replace) -> DomainResult<()> {
        if !self.remote.resumes() {
            return Err(DomainError::business_rule(
                "This server only takes files in one piece.",
                "UPLOADS_NOT_RESUMABLE",
            ));
        }
        self.admit(target, replace).await?;
        let folder = target.path.parent();
        // Only a hint: without an answer the write itself will tell.
        match self.remote.free_space(folder.as_str()).await {
            Ok(Some(free)) if free < size => Err(Failure::Full.about(target)),
            _ => Ok(()),
        }
    }

    async fn open_part(&self, part: &Part, offset: u64) -> DomainResult<Box<dyn OpenPart>> {
        let writer = self.remote.write(&part_name(part), offset).await;
        Ok(Box::new(RemotePart {
            writer: writer.map_err(|failure| failure.about(&part.folder))?,
            folder: part.folder.clone(),
        }))
    }

    async fn publish(&self, part: &Part, target: &Place, replace: &Replace) -> DomainResult<Entry> {
        self.put(&part_name(part), target, replace).await
    }

    async fn discard(&self, part: &Part) -> DomainResult<()> {
        let path = part_name(part);
        match self.remote.remove_file(&path).await {
            Ok(()) | Err(Failure::NotFound) => Ok(()),
            // FTP has no word for a missing file.
            Err(Failure::Refused(_))
                if matches!(self.remote.stat(&path).await, Err(Failure::NotFound)) =>
            {
                Ok(())
            }
            Err(failure) => Err(failure.about(&part.folder)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::sync::{Mutex, PoisonError};

    use super::*;

    /// Files without content on a server that only renames to a free name.
    struct Careful(Mutex<BTreeSet<String>>);

    impl Careful {
        fn with(files: &[&str]) -> Arc<Self> {
            let files = files.iter().map(|&name| name.to_owned());
            Arc::new(Self(Mutex::new(files.collect())))
        }

        fn files(&self) -> std::sync::MutexGuard<'_, BTreeSet<String>> {
            self.0.lock().unwrap_or_else(PoisonError::into_inner)
        }
    }

    #[async_trait]
    impl Remote for Careful {
        async fn stat(&self, path: &str) -> Outcome<Node> {
            let known = self.files().contains(path);
            known
                .then(|| Node {
                    name: path.to_owned(),
                    kind: NodeKind::File,
                    size: 0,
                    modified: None,
                    tag: None,
                })
                .ok_or(Failure::NotFound)
        }

        async fn list(&self, _path: &str) -> Outcome<Vec<Node>> {
            Err(Failure::Unsupported)
        }

        async fn open(&self, _path: &str) -> Outcome<(Node, Box<dyn Content>)> {
            Err(Failure::Unsupported)
        }

        async fn write(&self, _path: &str, _offset: u64) -> Outcome<Box<dyn Writer>> {
            Err(Failure::Unsupported)
        }

        async fn create_folder(&self, _path: &str) -> Outcome<()> {
            Err(Failure::Unsupported)
        }

        async fn rename(&self, source: &str, target: &str, _replace: bool) -> Outcome<()> {
            let mut files = self.files();
            if files.contains(target) || !files.remove(source) {
                return Err(Failure::Refused("550".to_owned()));
            }
            files.insert(target.to_owned());
            Ok(())
        }

        async fn remove_file(&self, path: &str) -> Outcome<()> {
            let removed = self.files().remove(path);
            removed.then_some(()).ok_or(Failure::NotFound)
        }

        async fn remove_folder(&self, _path: &str) -> Outcome<()> {
            Err(Failure::Unsupported)
        }
    }

    #[tokio::test]
    async fn replaces_on_a_server_that_only_renames_to_a_free_name() {
        let remote = Careful::with(&["docs/new", "docs/old"]);
        let store = RemoteStore::new(remote.clone());
        let target = EntryPath::parse("docs/old").expect("path");
        let replaced = store.replace("docs/new", &target).await;
        replaced.expect("replaces");
        assert_eq!(*remote.files(), BTreeSet::from(["docs/old".to_owned()]));
    }

    #[tokio::test]
    async fn keeps_the_old_file_when_the_new_one_cannot_replace_it() {
        let remote = Careful::with(&["docs/old"]);
        let store = RemoteStore::new(remote.clone());
        let target = EntryPath::parse("docs/old").expect("path");
        let replaced = store.replace("docs/gone", &target).await;
        assert!(matches!(replaced, Err(Failure::Refused(_))));
        assert_eq!(*remote.files(), BTreeSet::from(["docs/old".to_owned()]));
    }
}
