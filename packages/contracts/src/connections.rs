//! Other servers the app on a phone connects to. Each one shows up as a device: its files are
//! below `/api/devices/{id}`.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::files::ShareAccess;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ConnectionKind {
    Fileso,
    Smb,
    Sftp,
    Ftp,
    Webdav,
}

/// `GET /api/connections`
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ConnectionDto {
    pub id: String,
    pub kind: ConnectionKind,
    pub name: String,
    /// A host, or for Fileso and WebDAV a web address.
    pub address: String,
    pub port: Option<u16>,
    /// Where to start: for SMB the share, and a folder in it after a `/`.
    pub folder: String,
    pub user: String,
    /// Insists on TLS for FTP.
    pub encrypted: bool,
    pub saves_password: bool,
    /// It waits for its password, or for Fileso a sign-in.
    pub locked: bool,
}

/// `POST /api/connections` and `PUT /api/connections/{id}`. Tried before it is saved.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConnectionRequest {
    pub kind: ConnectionKind,
    pub name: String,
    pub address: String,
    pub port: Option<u16>,
    pub folder: String,
    pub user: String,
    /// `null` keeps the password, or signs in without one. For Fileso an access token.
    pub password: Option<String>,
    pub encrypted: bool,
    pub saves_password: bool,
    /// The host key or certificate that a person accepted, after the code `REMOTE_NOT_TRUSTED`.
    pub fingerprint: Option<String>,
}

/// `PUT /api/connections/{id}/password`
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PasswordRequest {
    pub password: String,
}

/// A folder of the phone that the owner's other devices can open.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SharedFolder {
    /// The storage the folder is on.
    pub share: String,
    pub path: String,
    pub access: ShareAccess,
}

/// `GET` and `PUT /api/sharing`
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Sharing {
    pub enabled: bool,
    /// The Fileso server that the phone is reached through.
    pub connection: Option<String>,
    /// What the other devices call the phone.
    pub name: String,
    pub folders: Vec<SharedFolder>,
}

/// `GET /api/sharing`
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SharingStatus {
    pub sharing: Sharing,
    /// The id the server knows the phone by.
    pub device: Option<String>,
}
