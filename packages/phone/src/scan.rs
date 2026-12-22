use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, SystemTime};

use fileso_contracts::Group;
use fileso_core::{EntryPath, ShareName};

use crate::Storage;

/// Apps keep their own files here, and Android lets no other app in.
const APP_FOLDER: &str = "Android";
/// Where browsers and other apps put what they download.
const DOWNLOADS: &str = "Download/";

const LARGE: u64 = 1_000_000_000;
const OLD: Duration = Duration::from_secs(90 * 24 * 60 * 60);

pub const GROUPS: [Group; 9] = [
    Group::Images,
    Group::Videos,
    Group::Music,
    Group::Documents,
    Group::Downloads,
    Group::LargeFiles,
    Group::OldDownloads,
    Group::Installers,
    Group::EmptyFolders,
];

/// A file or an empty folder, as it was during the scan.
#[derive(Clone, Debug)]
pub struct Found {
    pub share: ShareName,
    pub path: EntryPath,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub is_folder: bool,
    kind: Option<Group>,
}

impl Found {
    pub fn is_in(&self, group: Group, now: SystemTime) -> bool {
        let is_download = self.path.as_str().starts_with(DOWNLOADS);
        if self.is_folder {
            return group == Group::EmptyFolders;
        }
        match group {
            Group::All => true,
            Group::Downloads => is_download,
            Group::LargeFiles => self.size >= LARGE,
            Group::OldDownloads => {
                let age = self.modified.and_then(|time| now.duration_since(time).ok());
                is_download && age.is_some_and(|age| age >= OLD)
            }
            group => self.kind == Some(group),
        }
    }
}

/// Every file and empty folder, without hidden ones. Folders that cannot be read are left out.
pub fn scan(storages: &[Storage]) -> Vec<Found> {
    let mut found = Vec::new();
    for storage in storages {
        let mut open = vec![EntryPath::root()];
        while let Some(folder) = open.pop() {
            if let Err(error) = scan_folder(storage, &folder, &mut open, &mut found) {
                tracing::debug!(share = %storage.share, error = %error, "phone.scan.folder.skipped");
            }
        }
    }
    found
}

fn scan_folder(
    storage: &Storage,
    folder: &EntryPath,
    open: &mut Vec<EntryPath>,
    found: &mut Vec<Found>,
) -> io::Result<()> {
    let mut is_empty = true;
    for entry in fs::read_dir(storage.path.join(folder.as_str()))? {
        is_empty = false;
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name.starts_with('.') || (folder.is_root() && name == APP_FOLDER) {
            continue;
        }
        let Ok(path) = folder.child(&name) else {
            continue;
        };
        let kind = entry.file_type()?;
        if kind.is_dir() {
            open.push(path);
        } else if kind.is_file()
            && let Ok(metadata) = entry.metadata()
        {
            found.push(Found {
                share: storage.share.clone(),
                kind: kind_of(&name),
                path,
                size: metadata.len(),
                modified: metadata.modified().ok(),
                is_folder: false,
            });
        }
    }
    // Android creates the folders at the top, such as `Music`, and would create them again.
    if is_empty && !folder.is_root() && !folder.parent().is_root() {
        found.push(Found {
            share: storage.share.clone(),
            path: folder.clone(),
            size: 0,
            modified: None,
            is_folder: true,
            kind: None,
        });
    }
    Ok(())
}

fn kind_of(name: &str) -> Option<Group> {
    let ending = Path::new(name).extension()?.to_str()?.to_ascii_lowercase();
    if matches!(ending.as_str(), "apk" | "apks" | "xapk" | "apkm") {
        return Some(Group::Installers);
    }
    let kind = mime_guess::from_ext(&ending).first()?;
    match (kind.type_().as_str(), ending.as_str()) {
        ("image", _) => Some(Group::Images),
        ("video", _) => Some(Group::Videos),
        ("audio", _) => Some(Group::Music),
        (
            _,
            "txt" | "md" | "csv" | "rtf" | "pdf" | "epub" | "doc" | "docx" | "odt" | "xls" | "xlsx"
            | "ods" | "ppt" | "pptx" | "odp",
        ) => Some(Group::Documents),
        _ => None,
    }
}
