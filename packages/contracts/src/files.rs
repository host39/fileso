use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ShareAccess {
    ReadOnly,
    ReadWrite,
}

/// A folder the operator exposes.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ShareDto {
    pub name: String,
    pub access: ShareAccess,
}

/// `other` is a special file, or a link that is broken or leads out of the share.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum EntryType {
    File,
    Folder,
    Other,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct EntryDto {
    /// The last name of `path`, empty for the share itself.
    pub name: String,
    /// Names joined with `/`, relative to the share.
    pub path: String,
    pub kind: EntryType,
    /// A link, with everything else telling about its target.
    pub is_link: bool,
    /// Bytes of a file, `0` for anything else.
    pub size: u64,
    /// RFC 3339, in UTC.
    pub modified_at: Option<String>,
    /// Changes with the content. Send it as `If-Match` to replace only what you have seen.
    pub revision: String,
}

/// `POST /api/shares/{share}/folders`
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateFolderRequest {
    pub path: String,
}

/// A path in a share.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlaceDto {
    pub share: String,
    pub path: String,
}

/// `POST /api/entries/copy` and `POST /api/entries/move`
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TransferRequest {
    pub source: PlaceDto,
    /// The new path itself, not the folder to put it in.
    pub target: PlaceDto,
    /// Replace a file that is already there. A folder is never replaced.
    #[serde(default)]
    pub overwrite: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct CopyResult {
    pub entry: EntryDto,
    /// Links and special files inside a copied folder, which are left out.
    pub skipped: u64,
}
