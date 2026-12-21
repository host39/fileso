use std::io;

use cap_std::fs::{Dir, File, OpenOptions, PermissionsExt};

/// Copies the content of `source` into the empty folder `target`. Returns how many links and
/// special files were left out.
pub fn copy_folder(source: &Dir, target: &Dir) -> io::Result<u64> {
    let mut skipped = 0;
    let mut open = vec![(source.try_clone()?, target.try_clone()?)];
    while let Some((source, target)) = open.pop() {
        for entry in source.entries()? {
            let entry = entry?;
            let name = entry.file_name();
            let kind = entry.file_type()?;
            if is_staging(&name) {
                continue;
            }
            if kind.is_dir() {
                target.create_dir(&name)?;
                open.push((source.open_dir(&name)?, target.open_dir(&name)?));
            } else if kind.is_file() {
                let output =
                    target.open_with(&name, OpenOptions::new().write(true).create_new(true))?;
                copy_file(source.open(&name)?, output)?;
            } else {
                skipped += 1;
            }
        }
    }
    Ok(skipped)
}

/// Copies content, permission bits and the time of the last change. Disks that can share blocks
/// between files do so.
pub fn copy_file(source: File, target: File) -> io::Result<()> {
    let metadata = source.metadata()?;
    let mut source = source.into_std();
    let mut target = target.into_std();
    io::copy(&mut source, &mut target)?;
    let mode = std::os::unix::fs::PermissionsExt::from_mode(metadata.permissions().mode() & 0o777);
    target.set_permissions(mode)?;
    if let Ok(modified) = metadata.modified() {
        target.set_modified(modified.into_std())?;
    }
    Ok(())
}

/// Whether a copy of `folder` would leave something out.
pub fn has_links(folder: &Dir) -> io::Result<bool> {
    let mut open = vec![folder.try_clone()?];
    while let Some(folder) = open.pop() {
        for entry in folder.entries()? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                open.push(folder.open_dir(entry.file_name())?);
            } else if !kind.is_file() {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

pub fn is_staging(name: &std::ffi::OsStr) -> bool {
    name.as_encoded_bytes()
        .starts_with(fileso_core::STAGING_PREFIX.as_bytes())
}
