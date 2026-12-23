use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// What a device is, for its picture.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum DeviceKind {
    Desktop,
    Laptop,
    Phone,
    Server,
}

/// `GET /api/devices`
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct DeviceDto {
    pub id: String,
    pub name: String,
    pub kind: DeviceKind,
    /// Whether its shares can be reached right now.
    pub online: bool,
    /// RFC 3339, in UTC.
    pub created_at: String,
    /// When it last connected or disconnected. RFC 3339, in UTC.
    pub seen_at: Option<String>,
}

/// `POST /api/devices`
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RegisterDeviceRequest {
    /// 1 to 64 characters.
    pub name: String,
    pub kind: DeviceKind,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct RegisteredDevice {
    pub device: DeviceDto,
    /// The secret the device connects with. It cannot be shown again.
    pub key: String,
}
