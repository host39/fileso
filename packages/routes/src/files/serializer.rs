use std::time::SystemTime;

use fileso_contracts::{EntryDto, EntryType, ShareAccess, ShareDto};
use fileso_core::{Access, Entry, EntryKind, Share};
use jiff::Timestamp;

pub fn share_dto(share: &Share) -> ShareDto {
    ShareDto {
        name: share.name.to_string(),
        access: share_access(share.access),
    }
}

pub fn share_access(access: Access) -> ShareAccess {
    match access {
        Access::ReadOnly => ShareAccess::ReadOnly,
        Access::ReadWrite => ShareAccess::ReadWrite,
    }
}

pub fn entry_dto(entry: &Entry) -> EntryDto {
    EntryDto {
        name: entry.path.name().to_owned(),
        path: entry.path.to_string(),
        kind: match entry.kind {
            EntryKind::File => EntryType::File,
            EntryKind::Folder => EntryType::Folder,
            EntryKind::Other => EntryType::Other,
        },
        is_link: entry.is_link,
        size: entry.size,
        items: None,
        modified_at: entry.modified.and_then(rfc3339),
        revision: entry.revision.clone(),
    }
}

/// `None` for a time outside the years a timestamp can hold, which a damaged disk can report.
fn rfc3339(time: SystemTime) -> Option<String> {
    Timestamp::try_from(time).ok().map(|time| time.to_string())
}
