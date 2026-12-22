use std::io;

use cap_std::fs::{Dir, File, OpenOptions};
use fileso_core::{DomainError, DomainResult, Place, Replace, STAGING_PREFIX};
use rustix::fs::{AtFlags, RenameFlags, linkat, renameat_with, unlinkat};
use rustix::io::Errno;
use uuid::Uuid;

use crate::error::{changed, disk_error, is_other_disk, wrong_kind};
use crate::local_store::revision;

/// Unfinished content next to its destination. Dropping it before [`Staged::publish`] deletes it.
pub struct Staged {
    folder: Dir,
    name: String,
    published: bool,
}

impl Staged {
    pub fn new(folder: Dir) -> Self {
        Self {
            folder,
            name: format!("{STAGING_PREFIX}{}", Uuid::new_v4()),
            published: false,
        }
    }

    pub fn create_file(&self) -> io::Result<File> {
        self.folder
            .open_with(&self.name, OpenOptions::new().write(true).create_new(true))
    }

    pub fn create_folder(&self) -> io::Result<Dir> {
        self.folder.create_dir(&self.name)?;
        self.folder.open_dir(&self.name)
    }

    /// Gives the content its name. The caller has already written it to disk.
    pub fn publish(mut self, target: &Place, replace: &Replace) -> DomainResult<()> {
        put(
            (&self.folder, &self.name),
            (&self.folder, target.path.name()),
            target,
            replace,
        )?;
        self.published = true;
        sync_folder(&self.folder).map_err(|error| disk_error(error, target))
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        if self.published {
            return;
        }
        let removed = match self.folder.symlink_metadata(&self.name) {
            Ok(metadata) if metadata.is_dir() => self.folder.remove_dir_all(&self.name),
            Ok(_) => self.folder.remove_file(&self.name),
            Err(_) => return,
        };
        if let Err(error) = removed {
            tracing::warn!(error = %error, name = self.name, "storage.staging.cleanup.failed");
        }
    }
}

/// Renames `source` to `target` (a folder handle and a single name each) and applies `replace` to
/// what is already there. Fails with the disk's own error when the two are on different disks.
pub fn put(
    source: (&Dir, &str),
    target: (&Dir, &str),
    place: &Place,
    replace: &Replace,
) -> DomainResult<()> {
    let renamed = match replace {
        Replace::Never => rename_new(source, target),
        Replace::Always | Replace::Revision(_) => {
            replaceable(target, place, replace)?;
            source.0.rename(source.1, target.0, target.1)
        }
    };
    renamed.map_err(|error| {
        if is_other_disk(&error) {
            DomainError::business_rule("The destination is on another disk.", OTHER_DISK)
        } else {
            disk_error(error, place)
        }
    })
}

/// The code [`put`] fails with when a rename cannot do the job.
pub const OTHER_DISK: &str = "OTHER_DISK";

pub fn replaceable(target: (&Dir, &str), place: &Place, replace: &Replace) -> DomainResult<()> {
    let current = match target.0.symlink_metadata(target.1) {
        Ok(metadata) => Some(metadata),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(disk_error(error, place)),
    };
    if current.as_ref().is_some_and(cap_std::fs::Metadata::is_dir) {
        return Err(wrong_kind(place, "file"));
    }
    match replace {
        Replace::Revision(expected)
            if current.as_ref().map(revision).as_ref() != Some(expected) =>
        {
            Err(changed(place))
        }
        _ => Ok(()),
    }
}

/// A rename that fails when the target exists.
fn rename_new(source: (&Dir, &str), target: (&Dir, &str)) -> io::Result<()> {
    match renameat_with(
        source.0,
        source.1,
        target.0,
        target.1,
        RenameFlags::NOREPLACE,
    ) {
        // Some network and older disk formats lack the flag. A hard link also never replaces, but
        // only files can have one, and the shared storage of Android has none at all. Then a check
        // just before the rename has to do.
        Err(Errno::INVAL | Errno::NOSYS | Errno::NOTSUP) => {
            if !source.0.symlink_metadata(source.1)?.is_dir() {
                match linkat(source.0, source.1, target.0, target.1, AtFlags::empty()) {
                    Ok(()) => return Ok(unlinkat(source.0, source.1, AtFlags::empty())?),
                    Err(Errno::EXIST) => return Err(Errno::EXIST.into()),
                    Err(_) => {}
                }
            }
            if target.0.symlink_metadata(target.1).is_ok() {
                return Err(Errno::EXIST.into());
            }
            source.0.rename(source.1, target.0, target.1)
        }
        result => Ok(result?),
    }
}

/// Makes a rename in `folder` survive a power loss.
pub fn sync_folder(folder: &Dir) -> io::Result<()> {
    folder.open(".")?.sync_all()
}
