//! What only the app on a phone answers, about the files on that phone.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::files::EntryDto;

/// The main storage or a memory card.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct StorageDto {
    /// The share with its files.
    pub share: String,
    /// What Android calls it.
    pub name: String,
    pub removable: bool,
    /// Bytes.
    pub size: u64,
    pub free: u64,
}

/// Files that belong together, wherever they are. A file can be in several groups.
#[derive(
    Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, ToSchema,
)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum Group {
    /// Every file, for a search.
    All,
    Images,
    Videos,
    Music,
    Documents,
    Downloads,
    LargeFiles,
    OldDownloads,
    Installers,
    EmptyFolders,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct GroupSummary {
    pub group: Group,
    pub count: u64,
    pub size: u64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct FoundEntry {
    pub share: String,
    pub entry: EntryDto,
}
