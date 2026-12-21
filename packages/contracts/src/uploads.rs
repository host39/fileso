use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// `blocked` means that every byte arrived but the file could not take its place: see `problem`
/// and finish the upload under another name or by replacing what is there.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum UploadStatus {
    Receiving,
    Blocked,
    Finished,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct UploadProblem {
    /// For example `ENTRY_EXISTS`.
    pub code: String,
    pub message: String,
}

/// `GET /api/uploads` and `GET /api/uploads/{id}`
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct UploadDto {
    pub id: String,
    pub share: String,
    /// The path of the file once it is complete.
    pub path: String,
    pub size: u64,
    /// Bytes that are safely on disk.
    pub received: u64,
    pub status: UploadStatus,
    pub problem: Option<UploadProblem>,
    /// RFC 3339, in UTC. Each request that adds bytes moves it.
    pub expires_at: String,
}

/// `POST /api/uploads/{id}/finish`
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FinishUploadRequest {
    /// Where to store the file, in the share of the upload.
    pub path: String,
    /// Replace a file that is already there.
    #[serde(default)]
    pub overwrite: bool,
}
