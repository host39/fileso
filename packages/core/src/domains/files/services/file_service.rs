use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::domains::files::entities::{Access, Caller, Entry, EntryKind, Place, Share, ShareName};
use crate::domains::files::repositories::{ByteStream, Copied, Disk, FileStore, OpenFile, Replace};
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::{PaginatedResult, PaginationOptions};

/// A search answers with what it found by then.
const SEARCH_BUDGET: Duration = Duration::from_secs(10);

/// The result of a search.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Found {
    /// The least deep first.
    pub entries: Vec<Entry>,
    /// Whether the search saw every folder.
    pub is_complete: bool,
}

/// A disk with the shares on it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SharedDisk {
    pub disk: Disk,
    pub shares: Vec<ShareName>,
}

/// Every file operation of every protocol. This is the one place that decides whether a caller may
/// reach a share and whether the share may be changed.
pub struct FileService {
    shares: BTreeMap<ShareName, Share>,
    store: Arc<dyn FileStore>,
}

impl FileService {
    pub fn new(shares: Vec<Share>, store: Arc<dyn FileStore>) -> Self {
        Self {
            shares: shares
                .into_iter()
                .map(|share| (share.name.clone(), share))
                .collect(),
            store,
        }
    }

    /// The shares `caller` may use, by name.
    pub fn shares(&self, caller: Caller) -> Vec<Share> {
        self.shares
            .values()
            .filter(|share| share.admits(caller))
            .cloned()
            .collect()
    }

    pub async fn entry(&self, caller: Caller, place: &Place) -> DomainResult<Entry> {
        self.readable(caller, place)?;
        self.store.entry(place).await
    }

    pub async fn list(
        &self,
        caller: Caller,
        folder: &Place,
        page: PaginationOptions,
    ) -> DomainResult<PaginatedResult<Entry>> {
        self.readable(caller, folder)?;
        self.store.list(folder, page).await
    }

    /// How many entries each of `folders` holds, in their order.
    pub async fn count(
        &self,
        caller: Caller,
        folders: Vec<Place>,
    ) -> DomainResult<Vec<Option<u64>>> {
        for folder in &folders {
            self.readable(caller, folder)?;
        }
        Ok(self.store.count(folders).await)
    }

    /// Files and folders below `folder` whose name has every word of `text` in it. Links are
    /// found, but not followed.
    pub async fn search(
        &self,
        caller: Caller,
        folder: &Place,
        text: &str,
        with_hidden: bool,
        limit: usize,
    ) -> DomainResult<Found> {
        self.readable(caller, folder)?;
        let text = text.to_lowercase();
        let words: Vec<_> = text.split_whitespace().collect();
        if words.is_empty() {
            return Err(DomainError::validation("Type what to look for.").with_field("text"));
        }
        let everything = PaginationOptions {
            limit: u32::MAX,
            offset: 0,
        };
        let started = Instant::now();
        let mut found = Found {
            entries: Vec::new(),
            is_complete: true,
        };
        let mut waiting = VecDeque::from([folder.clone()]);
        while let Some(next) = waiting.pop_front() {
            if started.elapsed() > SEARCH_BUDGET {
                found.is_complete = false;
                break;
            }
            let inside = match self.store.list(&next, everything).await {
                Ok(inside) => inside.items,
                Err(error) if next == *folder => return Err(error),
                // Deleted meanwhile, or the server may not read it.
                Err(_) => continue,
            };
            for entry in inside {
                let name = entry.path.name();
                if name.starts_with('.') && !with_hidden {
                    continue;
                }
                if entry.kind == EntryKind::Folder && !entry.is_link {
                    waiting.push_back(Place::new(folder.share.clone(), entry.path.clone()));
                }
                let name = name.to_lowercase();
                if words.iter().all(|word| name.contains(word)) {
                    if found.entries.len() == limit {
                        found.is_complete = false;
                        return Ok(found);
                    }
                    found.entries.push(entry);
                }
            }
        }
        Ok(found)
    }

    /// The disks behind the shares `caller` may use. A share whose disk is not there is left out.
    pub async fn disks(&self, caller: Caller) -> Vec<SharedDisk> {
        let mut disks: Vec<SharedDisk> = Vec::new();
        for share in self.shares(caller) {
            let Ok(Some(disk)) = self.store.disk(&share.name).await else {
                continue;
            };
            match disks.iter_mut().find(|known| known.disk.id == disk.id) {
                Some(known) => known.shares.push(share.name),
                None => disks.push(SharedDisk {
                    disk,
                    shares: vec![share.name],
                }),
            }
        }
        disks
    }

    pub async fn open(&self, caller: Caller, place: &Place) -> DomainResult<Box<dyn OpenFile>> {
        self.readable(caller, place)?;
        self.store.open(place).await
    }

    pub async fn write(
        &self,
        caller: Caller,
        place: &Place,
        content: ByteStream,
        replace: Replace,
    ) -> DomainResult<Entry> {
        self.changeable(caller, place)?;
        self.store.write(place, content, replace).await
    }

    pub async fn create_folder(&self, caller: Caller, place: &Place) -> DomainResult<Entry> {
        self.changeable(caller, place)?;
        self.store.create_folder(place).await
    }

    pub async fn copy(
        &self,
        caller: Caller,
        source: &Place,
        target: &Place,
        replace: Replace,
    ) -> DomainResult<Copied> {
        self.readable(caller, source)?;
        self.changeable(caller, target)?;
        apart(source, target)?;
        self.store.copy(source, target, replace).await
    }

    pub async fn rename(
        &self,
        caller: Caller,
        source: &Place,
        target: &Place,
        replace: Replace,
    ) -> DomainResult<Entry> {
        self.changeable(caller, source)?;
        self.changeable(caller, target)?;
        apart(source, target)?;
        self.store.rename(source, target, replace).await
    }

    pub async fn delete(&self, caller: Caller, place: &Place, recursive: bool) -> DomainResult<()> {
        self.changeable(caller, place)?;
        self.store.delete(place, recursive).await
    }

    /// A share the caller may not use looks like one that does not exist.
    pub(crate) fn readable(&self, caller: Caller, place: &Place) -> DomainResult<&Share> {
        self.shares
            .get(&place.share)
            .filter(|share| share.admits(caller))
            .ok_or_else(|| DomainError::not_found("Share", place.share.as_str()))
    }

    /// The share itself belongs to the operator: only what is in it can change.
    pub(crate) fn changeable(&self, caller: Caller, place: &Place) -> DomainResult<()> {
        let share = self.readable(caller, place)?;
        if share.access == Access::ReadOnly {
            return Err(DomainError::forbidden(format!(
                "The share '{}' is read-only.",
                share.name
            )));
        }
        if place.path.is_root() {
            return Err(
                DomainError::validation("Name a file or folder inside the share.")
                    .with_field("path"),
            );
        }
        Ok(())
    }
}

/// Neither end of a copy or move may contain the other.
fn apart(source: &Place, target: &Place) -> DomainResult<()> {
    let nested = source.share == target.share
        && (target.path.is_within(&source.path) || source.path.is_within(&target.path));
    if nested {
        return Err(DomainError::business_rule(
            "The source and the destination must not contain each other.",
            "NESTED_DESTINATION",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use async_trait::async_trait;

    use super::*;
    use crate::domains::files::entities::EntryPath;

    /// Accepts everything, so only the service can refuse. Its folders hold what `tree` says.
    #[derive(Default)]
    struct OpenStore {
        tree: BTreeMap<&'static str, Vec<Entry>>,
    }

    fn entry(place: &Place) -> Entry {
        Entry {
            path: place.path.clone(),
            kind: EntryKind::File,
            is_link: false,
            size: 0,
            modified: None,
            revision: "1".to_owned(),
        }
    }

    #[async_trait]
    impl FileStore for OpenStore {
        async fn entry(&self, place: &Place) -> DomainResult<Entry> {
            Ok(entry(place))
        }
        async fn list(
            &self,
            folder: &Place,
            _page: PaginationOptions,
        ) -> DomainResult<PaginatedResult<Entry>> {
            let items = self.tree.get(folder.path.as_str()).cloned();
            let items = items.ok_or_else(|| DomainError::not_found("Entry", "gone"))?;
            Ok(PaginatedResult {
                total: items.len() as u64,
                items,
            })
        }
        async fn count(&self, folders: Vec<Place>) -> Vec<Option<u64>> {
            vec![Some(1); folders.len()]
        }
        async fn disk(&self, _share: &ShareName) -> DomainResult<Option<Disk>> {
            Ok(Some(Disk {
                id: 7,
                size: 10,
                free: 4,
            }))
        }
        async fn open(&self, _place: &Place) -> DomainResult<Box<dyn OpenFile>> {
            Err(DomainError::new("not used", "UNUSED"))
        }
        async fn write(
            &self,
            place: &Place,
            _content: ByteStream,
            _replace: Replace,
        ) -> DomainResult<Entry> {
            Ok(entry(place))
        }
        async fn create_folder(&self, place: &Place) -> DomainResult<Entry> {
            Ok(entry(place))
        }
        async fn copy(
            &self,
            _source: &Place,
            target: &Place,
            _replace: Replace,
        ) -> DomainResult<Copied> {
            Ok(Copied {
                entry: entry(target),
                skipped: 0,
            })
        }
        async fn rename(
            &self,
            _source: &Place,
            target: &Place,
            _replace: Replace,
        ) -> DomainResult<Entry> {
            Ok(entry(target))
        }
        async fn delete(&self, _place: &Place, _recursive: bool) -> DomainResult<()> {
            Ok(())
        }
    }

    fn place(share: &str, path: &str) -> Place {
        Place::new(
            ShareName::parse(share).expect("share"),
            EntryPath::parse(path).expect("path"),
        )
    }

    /// `archive` is read-only and open to 10.0.0.0/8, `inbox` is writable for owners only.
    fn service() -> FileService {
        service_with(OpenStore::default())
    }

    fn service_with(store: OpenStore) -> FileService {
        let share = |name: &str, access, networks: &[&str]| Share {
            name: ShareName::parse(name).expect("share"),
            access,
            networks: networks
                .iter()
                .map(|network| network.parse().expect("network"))
                .collect(),
        };
        FileService::new(
            vec![
                share("archive", Access::ReadOnly, &["10.0.0.0/8"]),
                share("inbox", Access::ReadWrite, &[]),
            ],
            Arc::new(store),
        )
    }

    fn neighbor() -> Caller {
        Caller::Network("10.0.0.9".parse().expect("address"))
    }

    #[test]
    fn lists_only_the_shares_a_caller_may_use() {
        let names = |caller| {
            service()
                .shares(caller)
                .into_iter()
                .map(|share| share.name.to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(names(Caller::Owner), ["archive", "inbox"]);
        assert_eq!(names(neighbor()), ["archive"]);
        assert!(names(Caller::Network("8.8.8.8".parse().expect("address"))).is_empty());
    }

    #[tokio::test]
    async fn hides_a_share_from_callers_it_does_not_admit() {
        let hidden = service()
            .entry(neighbor(), &place("inbox", "a"))
            .await
            .expect_err("hidden");
        assert_eq!(hidden.to_string(), "Share with id 'inbox' not found");
        assert!(
            service()
                .entry(neighbor(), &place("archive", "a"))
                .await
                .is_ok()
        );
    }

    #[tokio::test]
    async fn refuses_every_change_to_a_read_only_share() {
        let service = service();
        let (kept, open) = (place("archive", "a"), place("inbox", "b"));
        let empty = || Box::pin(NoBytes) as ByteStream;
        let results = [
            service
                .write(Caller::Owner, &kept, empty(), Replace::Always)
                .await
                .err(),
            service.create_folder(Caller::Owner, &kept).await.err(),
            service.delete(Caller::Owner, &kept, true).await.err(),
            service
                .copy(Caller::Owner, &open, &kept, Replace::Never)
                .await
                .err(),
            service
                .rename(Caller::Owner, &kept, &open, Replace::Never)
                .await
                .err(),
        ];
        for error in results {
            assert_eq!(error.expect("refused").code(), "FORBIDDEN");
        }
        assert!(
            service
                .copy(Caller::Owner, &kept, &open, Replace::Never)
                .await
                .is_ok()
        );
    }

    #[tokio::test]
    async fn searches_names_below_a_folder() {
        let item = |path: &str, kind, is_link| Entry {
            kind,
            is_link,
            ..entry(&place("inbox", path))
        };
        let tree = BTreeMap::from([
            (
                "",
                vec![
                    item("Beach Trips", EntryKind::Folder, false),
                    item("linked", EntryKind::Folder, true),
                    item("locked", EntryKind::Folder, false),
                    item(".cache", EntryKind::Folder, false),
                ],
            ),
            (
                "Beach Trips",
                vec![item("Beach Trips/trip-beach.mp4", EntryKind::File, false)],
            ),
            (
                "linked",
                vec![item("linked/beach trip", EntryKind::File, false)],
            ),
            (
                ".cache",
                vec![item(".cache/beach trip", EntryKind::File, false)],
            ),
        ]);
        let service = service_with(OpenStore { tree });
        let search = async |text, with_hidden, limit| {
            let root = place("inbox", "");
            let found = service.search(Caller::Owner, &root, text, with_hidden, limit);
            let found = found.await.expect("found");
            let paths = found.entries.iter().map(|entry| entry.path.to_string());
            (paths.collect::<Vec<_>>(), found.is_complete)
        };
        let (near, far) = (
            "Beach Trips".to_owned(),
            "Beach Trips/trip-beach.mp4".to_owned(),
        );
        let hidden = ".cache/beach trip".to_owned();
        assert_eq!(
            search("TRIP  beach", false, 9).await,
            (vec![near.clone(), far.clone()], true)
        );
        assert_eq!(search("beach", false, 1).await, (vec![near.clone()], false));
        assert_eq!(
            search("beach", true, 9).await,
            (vec![near, far, hidden], true)
        );

        let root = place("inbox", "");
        let nothing = service.search(Caller::Owner, &root, " ", false, 9).await;
        assert_eq!(nothing.expect_err("refused").code(), "VALIDATION_ERROR");
        let stranger = service.search(neighbor(), &root, "beach", false, 9).await;
        assert_eq!(stranger.expect_err("hidden").code(), "ENTITY_NOT_FOUND");
    }

    #[tokio::test]
    async fn groups_the_shares_a_caller_may_use_by_disk() {
        let names = async |caller| {
            let disks = service().disks(caller).await;
            let names = |disk: &SharedDisk| disk.shares.iter().map(ToString::to_string).collect();
            disks.iter().map(names).collect::<Vec<Vec<String>>>()
        };
        assert_eq!(names(Caller::Owner).await, [["archive", "inbox"]]);
        assert_eq!(names(neighbor()).await, [["archive"]]);
    }

    #[tokio::test]
    async fn protects_the_share_itself() {
        let error = service()
            .delete(Caller::Owner, &place("inbox", ""), true)
            .await
            .expect_err("refused");
        assert_eq!(error.code(), "VALIDATION_ERROR");
    }

    #[tokio::test]
    async fn refuses_a_destination_inside_its_source() {
        for (source, target) in [("a", "a/b"), ("a/b", "a"), ("a", "a")] {
            let error = service()
                .rename(
                    Caller::Owner,
                    &place("inbox", source),
                    &place("inbox", target),
                    Replace::Always,
                )
                .await
                .expect_err("refused");
            assert_eq!(error.code(), "NESTED_DESTINATION");
        }
    }

    struct NoBytes;

    impl futures_core::Stream for NoBytes {
        type Item = std::io::Result<bytes::Bytes>;

        fn poll_next(
            self: std::pin::Pin<&mut Self>,
            _context: &mut std::task::Context<'_>,
        ) -> std::task::Poll<Option<Self::Item>> {
            std::task::Poll::Ready(None)
        }
    }
}
