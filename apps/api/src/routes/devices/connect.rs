use axum::extract::{Request, State};
use axum::http::header::{AUTHORIZATION, CONNECTION, UPGRADE};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use fileso_contracts::ErrorResponse;
use fileso_core::{DeviceKey, DomainError, DomainResult};
use fileso_middleware::HttpError;
use fileso_tunnel::{DEVICE_ID_HEADER, PROTOCOL};
use hyper::upgrade::OnUpgrade;
use rsauth::bearer;
use uuid::Uuid;

use crate::config::AppState;

/// For the device program, not for clients: turns the connection around, so that the server sends
/// requests to the device.
#[utoipa::path(
    get,
    path = "/devices/connect",
    tag = "devices",
    responses(
        (status = SWITCHING_PROTOCOLS, description = "The device is online while the connection lasts"),
        (status = UNAUTHORIZED, description = "The key is unknown", body = ErrorResponse),
        (status = UPGRADE_REQUIRED, description = "The request does not ask for the upgrade, or a proxy removed it", body = ErrorResponse)
    )
)]
pub async fn connect(
    State(state): State<AppState>,
    mut request: Request,
) -> Result<Response, HttpError> {
    let key = text(request.headers(), &AUTHORIZATION)
        .and_then(bearer)
        .and_then(DeviceKey::parse);
    let device = match key {
        Some(key) => state.devices.identify(&key).await?,
        None => None,
    };
    let device = device.ok_or_else(|| {
        HttpError::status(
            StatusCode::UNAUTHORIZED,
            "The device key is not valid.",
            "UNAUTHORIZED",
        )
    })?;
    let is_upgrade = text(request.headers(), &UPGRADE) == Some(PROTOCOL);
    let upgrade = request.extensions_mut().remove::<OnUpgrade>();
    let Some(upgrade) = upgrade.filter(|_| is_upgrade) else {
        return Err(HttpError::status(
            StatusCode::UPGRADE_REQUIRED,
            "A device must ask to upgrade the connection. A proxy in between must allow it.",
            "UPGRADE_REQUIRED",
        ));
    };

    tokio::spawn(async move {
        if let Err(error) = hold(&state, device.id, upgrade).await {
            tracing::warn!(device = %device.id, error = %error, "api.devices.connection.failed");
        }
    });
    let headers = [
        (CONNECTION, HeaderValue::from_static("upgrade")),
        (UPGRADE, HeaderValue::from_static(PROTOCOL)),
        (
            HeaderName::from_static(DEVICE_ID_HEADER),
            HeaderValue::from_str(&device.id.to_string())
                .map_err(|error| DomainError::internal("api.devices.id.invalid", error))?,
        ),
    ];
    Ok((StatusCode::SWITCHING_PROTOCOLS, headers).into_response())
}

async fn hold(state: &AppState, id: Uuid, upgrade: OnUpgrade) -> DomainResult<()> {
    let failed = |error| DomainError::internal("api.devices.upgrade.failed", error);
    let stream = upgrade.await.map_err(failed)?;
    let line = state.hub.attach(id, stream).await.map_err(failed)?;
    // After attaching: a device that is removed from here on is also disconnected.
    if state.devices.saw(id).await? {
        tracing::info!(device = %id, "api.devices.connected");
        let ended = line.await.err().map(|error| error.to_string());
        tracing::info!(device = %id, error = ended, "api.devices.disconnected");
        state.devices.saw(id).await?;
    } else {
        state.hub.detach(id);
    }
    Ok(())
}

fn text<'a>(headers: &'a HeaderMap, name: &HeaderName) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}
