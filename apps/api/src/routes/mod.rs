//! Route modules. Each exposes `router()` with its OpenAPI-documented handlers; mount it here.

pub mod devices;
#[cfg(feature = "docs")]
pub mod docs;
pub mod downloads;
pub mod health;
pub mod server;
pub mod web;

use axum::middleware::{from_fn, from_fn_with_state};
use fileso_contracts::ErrorResponse;
use fileso_middleware::{Gate, deadline, gate};
use fileso_routes::FilesState;
use rsauth::RsAuth;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::config::AppState;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Fileso API",
        version = "0.0.0",
        description = "Files in the folders a server shares."
    ),
    tags(
        (name = "files", description = "Shares, entries and file content"),
        (name = "uploads", description = "Uploads that survive a dropped connection (tus 1.0)"),
        (name = "devices", description = "Devices of the owner and whether they are online"),
        (name = "health", description = "Liveness and readiness checks")
    ),
    components(schemas(ErrorResponse))
)]
pub struct ApiDoc;

/// Every documented route, collected into one router plus the OpenAPI document. File transfers
/// have no request deadline: they limit how long a client may be silent instead.
pub fn router(auth: &RsAuth, files_gate: Gate, files: FilesState) -> OpenApiRouter<AppState> {
    let files = fileso_routes::quick()
        .layer(from_fn(deadline))
        .merge(fileso_routes::transfers())
        .with_state(files);
    let files = files
        .merge(
            devices::router()
                .merge(downloads::router())
                .merge(server::router())
                .layer(from_fn(deadline)),
        )
        .merge(devices::files())
        .layer(from_fn_with_state(files_gate, gate));
    let connections = devices::connections().layer(from_fn(deadline));
    let accounts = auth.router().layer(from_fn(deadline));
    // utoipa fills `info.license` from the workspace `license` in Cargo.toml.
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(health::router().layer(from_fn(deadline)))
        .nest("/api", accounts.merge(files).merge(connections))
}
