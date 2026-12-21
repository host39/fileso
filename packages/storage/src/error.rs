use std::io::{self, ErrorKind};

use fileso_core::{DomainError, Place};
use rustix::io::Errno;

/// Turns a disk error about `place` into the message a client can act on.
pub fn disk_error(error: io::Error, place: &Place) -> DomainError {
    match error.kind() {
        ErrorKind::NotFound => DomainError::not_found("Entry", place.path.as_str()),
        ErrorKind::AlreadyExists => {
            DomainError::business_rule(format!("'{}' already exists.", place.path), "ENTRY_EXISTS")
        }
        ErrorKind::DirectoryNotEmpty => DomainError::business_rule(
            format!("The folder '{}' is not empty.", place.path),
            "FOLDER_NOT_EMPTY",
        ),
        ErrorKind::NotADirectory => wrong_kind(place, "folder"),
        ErrorKind::IsADirectory => wrong_kind(place, "file"),
        ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => {
            tracing::warn!(share = %place.share, error = %error, "storage.access.denied");
            DomainError::forbidden(format!(
                "The server is not allowed to do this with '{}'.",
                place.path
            ))
        }
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => DomainError::business_rule(
            "There is not enough space on the disk of this share.",
            "STORAGE_FULL",
        ),
        // An upload that stops early, not a failure of the disk.
        ErrorKind::UnexpectedEof
        | ErrorKind::ConnectionReset
        | ErrorKind::BrokenPipe
        | ErrorKind::TimedOut => DomainError::new(
            "The upload stopped before the file was complete.",
            "UPLOAD_INTERRUPTED",
        ),
        ErrorKind::InvalidFilename => {
            DomainError::validation("The name is too long or not allowed on this disk.")
                .with_field("path")
        }
        _ => DomainError::internal("storage.disk.failed", error),
    }
}

pub fn wrong_kind(place: &Place, expected: &str) -> DomainError {
    DomainError::business_rule(
        format!("'{}' is not a {expected}.", place.path),
        "WRONG_ENTRY_KIND",
    )
}

pub fn changed(place: &Place) -> DomainError {
    DomainError::business_rule(
        format!("'{}' has changed since you last read it.", place.path),
        "ENTRY_CHANGED",
    )
}

pub fn is_other_disk(error: &io::Error) -> bool {
    Errno::from_io_error(error) == Some(Errno::XDEV)
}
