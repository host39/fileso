use std::cmp::Reverse;
use std::sync::Arc;
use std::time::SystemTime;

use fileso_contracts::{FoundEntry, Group, GroupSummary, ListResponse, StorageDto};
use fileso_core::{Caller, DomainError, DomainResult, FileService, PaginationOptions, Place};
use fileso_routes::files::entry_dto;
use tokio::sync::Mutex;

use crate::Storage;
use crate::scan::{Found, GROUPS, scan};

/// Finds files on every storage by what they are.
pub struct Library {
    storages: Arc<[Storage]>,
    files: Arc<FileService>,
    last: Mutex<Option<Arc<Vec<Found>>>>,
}

impl Library {
    pub fn new(storages: Vec<Storage>, files: Arc<FileService>) -> Self {
        Self {
            storages: storages.into(),
            files,
            last: Mutex::new(None),
        }
    }

    pub fn storages(&self) -> Vec<StorageDto> {
        let describe = |storage: &Storage| {
            let disk = rustix::fs::statvfs(&storage.path);
            let bytes = |blocks: u64, size: u64| blocks.saturating_mul(size);
            let (size, free) = disk.map_or((0, 0), |disk| {
                (
                    bytes(disk.f_blocks, disk.f_frsize),
                    bytes(disk.f_bavail, disk.f_frsize),
                )
            });
            StorageDto {
                share: storage.share.to_string(),
                name: storage.name.clone(),
                removable: storage.removable,
                size,
                free,
            }
        };
        self.storages.iter().map(describe).collect()
    }

    /// Looks through the storages again and counts what is in each group.
    pub async fn summary(&self) -> DomainResult<Vec<GroupSummary>> {
        let found = self.found(true).await?;
        let now = SystemTime::now();
        let count = |group| {
            let sizes = found
                .iter()
                .filter(|found| found.is_in(group, now))
                .map(|found| found.size);
            let (count, size) = sizes.fold((0, 0), |(count, sum), size| (count + 1, sum + size));
            GroupSummary { group, count, size }
        };
        Ok(GROUPS.into_iter().map(count).collect())
    }

    /// The entries of `group` with `text` in their name. Groups for cleaning up start with the
    /// largest, others with the newest.
    pub async fn list(
        &self,
        group: Group,
        text: &str,
        page: PaginationOptions,
    ) -> DomainResult<ListResponse<FoundEntry>> {
        let found = self.found(false).await?;
        let (text, now) = (text.trim().to_lowercase(), SystemTime::now());
        let mut matching: Vec<&Found> = found
            .iter()
            .filter(|found| found.is_in(group, now))
            .filter(|found| found.path.name().to_lowercase().contains(&text))
            .collect();
        match group {
            Group::LargeFiles | Group::OldDownloads | Group::Installers | Group::EmptyFolders => {
                matching.sort_by_key(|found| (Reverse(found.size), found.path.as_str()));
            }
            _ => matching.sort_by_key(|found| (Reverse(found.modified), found.path.as_str())),
        }

        let total = matching.len() as u64;
        let mut items = Vec::new();
        let wanted = matching.into_iter().skip(page.offset as usize);
        for found in wanted.take(page.limit as usize) {
            let place = Place::new(found.share.clone(), found.path.clone());
            // Deleted or replaced since the scan.
            let Ok(entry) = self.files.entry(Caller::Owner, &place).await else {
                continue;
            };
            items.push(FoundEntry {
                share: place.share.to_string(),
                entry: entry_dto(&entry),
            });
        }
        Ok(ListResponse { items, total })
    }

    /// One scan at a time. Whoever waits for it takes its result.
    async fn found(&self, again: bool) -> DomainResult<Arc<Vec<Found>>> {
        let mut last = self.last.lock().await;
        if let Some(found) = last.as_ref().filter(|_| !again) {
            return Ok(found.clone());
        }
        let storages = self.storages.clone();
        let found = tokio::task::spawn_blocking(move || scan(&storages))
            .await
            .map_err(|error| DomainError::internal("phone.scan.failed", error))?;
        let found = Arc::new(found);
        *last = Some(found.clone());
        Ok(found)
    }
}
