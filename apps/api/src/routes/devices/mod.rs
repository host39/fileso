//! Devices of the owner: register and list them (`manage`), let them connect (`connect`), and
//! pass requests on to them (`forward`). See `docs/devices.md`.

mod connect;
mod forward;
mod manage;
#[cfg(test)]
mod tests;

use axum::Router;
use axum::routing::any;
use fileso_core::{DomainError, DomainResult};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;

/// Routes that answer within the request deadline.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(manage::list, manage::register))
        .routes(routes!(manage::remove))
}

/// The JSON routes of [`fileso_routes`] on a device.
pub fn files() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .route("/devices/{id}/disks", any(forward::forward))
        .route("/devices/{id}/shares", any(forward::forward))
        .route("/devices/{id}/shares/{*path}", any(forward::forward))
        .route("/devices/{id}/entries/{*path}", any(forward::forward))
        .route("/devices/{id}/uploads", any(forward::forward))
        .route("/devices/{id}/uploads/{*path}", any(forward::forward))
}

/// Where a device connects. It proves itself with its key, not with an account.
pub fn connections() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(connect::connect))
}

/// WebDAV on a device.
pub fn dav() -> Router<AppState> {
    Router::new()
        .route("/api/devices/{id}/dav", any(forward::forward))
        .route("/api/devices/{id}/dav/", any(forward::forward))
        .route("/api/devices/{id}/dav/{*path}", any(forward::forward))
}

/// An id that cannot exist is a device that does not.
pub fn device_id(text: &str) -> DomainResult<Uuid> {
    text.parse()
        .map_err(|_| DomainError::not_found("Device", text))
}
