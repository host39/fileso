//! Copies that the app on a phone makes by itself, whether its screen is open or not.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// A file or folder on some device.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LocationDto {
    /// `null` for the phone itself.
    pub device: Option<String>,
    pub share: String,
    pub path: String,
}

/// `POST /api/transfers`
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StartTransferRequest {
    pub source: LocationDto,
    /// The new path itself, not the folder to put it in.
    pub target: LocationDto,
    /// Delete the source once everything arrived.
    pub moves: bool,
    /// Replace files that are already there. A folder gets the new files added.
    pub overwrite: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum TransferState {
    Waiting,
    /// Also while it waits for a lost connection, with a `message`.
    Running,
    Paused,
    Failed,
    /// The name is in use, so a person has to decide.
    Taken,
    Finished,
}

/// `GET /api/transfers`
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct TransferDto {
    pub id: String,
    pub source: LocationDto,
    pub target: LocationDto,
    pub moves: bool,
    /// Bytes, 0 until they are counted.
    pub size: u64,
    pub sent: u64,
    /// Bytes per second, 0 while unknown.
    pub speed: u64,
    pub state: TransferState,
    pub message: Option<String>,
    /// RFC 3339, in UTC.
    pub finished_at: Option<String>,
}

/// `POST /api/transfers/{id}/settle`, for one whose name is taken.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SettleTransferRequest {
    /// `false` uses a free name next to it.
    pub overwrite: bool,
}
