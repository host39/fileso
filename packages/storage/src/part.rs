//! The files of unfinished uploads, next to where they will end up.

use std::io;

use async_trait::async_trait;
use bytes::Bytes;
use cap_std::fs::{Dir, OpenOptions};
use fileso_core::{
    DomainError, DomainResult, Entry, OpenPart, Part, PartStore, Place, Replace, STAGING_PREFIX,
};
use tokio::io::AsyncWriteExt;

use crate::error::disk_error;
use crate::local_store::{LocalStore, blocking};
use crate::staging::{put, replaceable, sync_folder};

struct LocalPart {
    file: tokio::fs::File,
    folder: Place,
}

#[async_trait]
impl OpenPart for LocalPart {
    async fn write(&mut self, bytes: Bytes) -> DomainResult<()> {
        let written = self.file.write_all(&bytes).await;
        written.map_err(|error| disk_error(error, &self.folder))
    }

    async fn sync(&mut self) -> DomainResult<()> {
        // `sync_data` waits for the writes that tokio still holds, and reports their errors.
        let synced = self.file.sync_data().await;
        synced.map_err(|error| disk_error(error, &self.folder))
    }
}

fn name(part: &Part) -> String {
    format!("{STAGING_PREFIX}{}", part.id)
}

fn open(folder: &Dir, name: &str, offset: u64) -> io::Result<std::fs::File> {
    // Only a new upload may create the file: later, a missing one means that bytes are lost.
    let file = folder.open_with(
        name,
        OpenOptions::new()
            .append(true)
            .create(offset == 0)
            .truncate(false),
    )?;
    if file.metadata()?.len() < offset {
        return Err(io::ErrorKind::NotFound.into());
    }
    file.set_len(offset)?;
    if offset == 0 {
        sync_folder(folder)?;
    }
    Ok(file.into_std())
}

/// Bytes that the server may still write to the disk of `folder`.
fn free_space(folder: &Dir) -> io::Result<u64> {
    let disk = rustix::fs::fstatvfs(folder.open(".")?)?;
    Ok(disk.f_bavail.saturating_mul(disk.f_frsize))
}

#[async_trait]
impl PartStore for LocalStore {
    async fn check(&self, target: &Place, size: u64, replace: &Replace) -> DomainResult<()> {
        let (store, target, replace) = (self.clone(), target.clone(), replace.clone());
        blocking(move || {
            let folder = store.parent(&target)?;
            let from_disk = |error| disk_error(error, &target);
            if replace == Replace::Never && folder.symlink_metadata(target.path.name()).is_ok() {
                return Err(from_disk(io::ErrorKind::AlreadyExists.into()));
            }
            replaceable((&folder, target.path.name()), &target, &replace)?;
            if free_space(&folder).map_err(from_disk)? < size {
                return Err(from_disk(io::ErrorKind::StorageFull.into()));
            }
            Ok(())
        })
        .await
    }

    async fn open_part(&self, part: &Part, offset: u64) -> DomainResult<Box<dyn OpenPart>> {
        let (store, part) = (self.clone(), part.clone());
        blocking(move || {
            let folder = store.folder(&part.folder)?;
            let file = open(&folder, &name(&part), offset)
                .map_err(|error| disk_error(error, &part.folder))?;
            Ok(Box::new(LocalPart {
                file: tokio::fs::File::from_std(file),
                folder: part.folder,
            }) as Box<dyn OpenPart>)
        })
        .await
    }

    async fn publish(&self, part: &Part, target: &Place, replace: &Replace) -> DomainResult<Entry> {
        let (store, part) = (self.clone(), part.clone());
        let (target, replace) = (target.clone(), replace.clone());
        blocking(move || {
            let from = store.folder(&part.folder)?;
            let into = store.parent(&target)?;
            put(
                (&from, &name(&part)),
                (&into, target.path.name()),
                &target,
                &replace,
            )?;
            sync_folder(&into).map_err(|error| disk_error(error, &target))?;
            store.read_entry(&target)
        })
        .await
    }

    async fn discard(&self, part: &Part) -> DomainResult<()> {
        let (store, part) = (self.clone(), part.clone());
        blocking(move || {
            let removed = store.folder(&part.folder).and_then(|folder| {
                folder
                    .remove_file(name(&part))
                    .map_err(|error| disk_error(error, &part.folder))
            });
            match removed {
                Err(DomainError::EntityNotFound { .. }) => Ok(()),
                result => result,
            }
        })
        .await
    }
}
