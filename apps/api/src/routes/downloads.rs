//! Links a browser can follow by itself, to save a file or to play it.

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use axum::http::header::AUTHORIZATION;
use fileso_contracts::{DetailsResponse, DownloadLink, DownloadRequest, ErrorResponse};
use fileso_middleware::{HttpError, JsonBody};
use fileso_routes::files::{percent_encode, place};
use rsauth::bearer;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
use crate::routes::devices::device_id;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(create))
}

/// The link opens one file for reading, for 12 hours, and ends when the caller signs out. It says
/// nothing about whether the file exists.
#[utoipa::path(
    post,
    path = "/downloads",
    tag = "files",
    request_body = DownloadRequest,
    responses(
        (status = OK, description = "The link", body = DetailsResponse<DownloadLink>),
        (status = BAD_REQUEST, description = "The share or path is not valid", body = ErrorResponse),
        (status = UNAUTHORIZED, description = "Not signed in", body = ErrorResponse)
    )
)]
async fn create(
    State(state): State<AppState>,
    headers: HeaderMap,
    JsonBody(input): JsonBody<DownloadRequest>,
) -> Result<Json<DetailsResponse<DownloadLink>>, HttpError> {
    let place = place(&input.share, &input.path)?;
    let device = match &input.device {
        Some(id) => format!("/devices/{}", device_id(id)?),
        None => String::new(),
    };
    let share = place.share.to_string();
    let path = percent_encode(&place.path.to_string());
    let address = format!("/api{device}/shares/{share}/content?path={path}");
    let token = headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(bearer);
    // Someone on a network that the share lists needs no ticket.
    let url = match token {
        Some(token) => state.tickets.issue(&address, token),
        None => address,
    };
    Ok(Json(DetailsResponse {
        data: DownloadLink { url },
    }))
}
