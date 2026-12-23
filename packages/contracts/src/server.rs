use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::files::ShareAccess;

/// `GET /api/server`
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ServerDto {
    /// What the operator calls the server.
    pub name: String,
    /// How long an unfinished upload stays after its last byte.
    pub uploads_kept_days: u64,
    /// How the operator set up the shares. Empty for callers without an account.
    pub shares: Vec<ServerShareDto>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ServerShareDto {
    pub name: String,
    pub access: ShareAccess,
    /// The folder as the server sees it.
    pub folder: String,
    /// Networks that need no account for the share, in CIDR form.
    pub networks: Vec<String>,
}
