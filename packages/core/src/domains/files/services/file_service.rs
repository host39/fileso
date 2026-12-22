use std::collections::BTreeMap;
use std::sync::Arc;

use crate::domains::files::entities::{Access, Caller, Entry, Place, Share, ShareName};
use crate::domains::files::repositories::{ByteStream, Copied, FileStore, OpenFile, Replace};
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::{PaginatedResult, PaginationOptions};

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
    use crate::domains::files::entities::{EntryKind, EntryPath};

    /// Accepts everything, so only the service can refuse.
    struct OpenStore;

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
            _folder: &Place,
            _page: PaginationOptions,
        ) -> DomainResult<PaginatedResult<Entry>> {
            Ok(PaginatedResult {
                items: Vec::new(),
                total: 0,
            })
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
            Arc::new(OpenStore),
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
