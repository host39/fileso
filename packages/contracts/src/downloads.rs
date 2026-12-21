use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// `POST /api/downloads`
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DownloadRequest {
    /// The id of the device that holds the file, or `null` for the server's own files.
    pub device: Option<String>,
    pub share: String,
    pub path: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct DownloadLink {
    /// Path on this server that `GET` answers with the file. It works without an `Authorization`
    /// header, for this file only.
    pub url: String,
}
