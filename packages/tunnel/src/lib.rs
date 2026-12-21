//! How the server reaches a device that nobody can connect to (ADR-011).
//!
//! The device opens an ordinary HTTP connection to the server and asks to upgrade it to
//! [`PROTOCOL`]. From then on the roles are reversed: the server sends HTTP/2 requests through it
//! and the device answers them with the same routes the server has for its own shares.
//!
//! [`Hub`] is the server's end, `agent` the device's.

#[cfg(feature = "agent")]
pub mod agent;
mod headers;
mod hub;

use std::time::Duration;

pub use crate::headers::{request_headers, response_headers};
pub use crate::hub::{Hub, Offline};

/// The name in the `Upgrade` header.
pub const PROTOCOL: &str = "fileso-device";
/// Where a device connects.
pub const CONNECT_PATH: &str = "/api/devices/connect";
/// Tells the device its id, which is part of the paths it serves.
pub const DEVICE_ID_HEADER: &str = "fileso-device-id";

/// Where the server and the device itself mount the JSON routes of a device.
pub fn api_prefix(id: uuid::Uuid) -> String {
    format!("/api/devices/{id}")
}

/// Where the server and the device itself mount WebDAV for a device.
pub fn dav_prefix(id: uuid::Uuid) -> String {
    format!("{}/dav", api_prefix(id))
}

/// Both ends ask for a sign of life this often. It also keeps proxies from closing the connection.
const PING_EVERY: Duration = Duration::from_secs(20);
/// Without an answer for this long the connection counts as lost.
const PING_PATIENCE: Duration = Duration::from_secs(15);
