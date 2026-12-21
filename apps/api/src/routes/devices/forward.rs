use axum::extract::{OriginalUri, RawPathParams, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use fileso_core::DeviceService;
use fileso_middleware::{FileCaller, HttpError};
use fileso_tunnel::Offline;

use crate::config::AppState;
use crate::routes::devices::device_id;

/// Lets the owner through to a device. The device itself decides about its shares.
pub async fn forward(
    State(state): State<AppState>,
    FileCaller(caller): FileCaller,
    path: RawPathParams,
    OriginalUri(uri): OriginalUri,
    mut request: Request,
) -> Result<Response, HttpError> {
    DeviceService::admit(caller)?;
    let id = path.iter().find(|(name, _)| *name == "id");
    let id = device_id(id.map_or("", |(_, id)| id))?;
    // Without the prefix that nesting removed, the device would not know the path.
    *request.uri_mut() = uri;
    state.hub.forward(id, request).await.map_err(|Offline| {
        HttpError::status(
            StatusCode::SERVICE_UNAVAILABLE,
            "The device is not connected.",
            "DEVICE_OFFLINE",
        )
    })
}
