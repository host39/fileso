use std::time::SystemTime;

use crate::domains::files::entities::EntryPath;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntryKind {
    File,
    Folder,
    /// A device, a socket, or a link that is broken or leads out of the share. It can be listed
    /// and deleted, but not opened.
    Other,
}

/// A file or folder as it is on disk at one moment.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry {
    pub path: EntryPath,
    pub kind: EntryKind,
    /// A link, with everything else telling about its target. Some servers only say so in the list
    /// of a folder.
    pub is_link: bool,
    /// Bytes of a file, `0` for anything else.
    pub size: u64,
    pub modified: Option<SystemTime>,
    /// Changes whenever the content does, so a client can tell a stale copy from a current one.
    pub revision: String,
}
