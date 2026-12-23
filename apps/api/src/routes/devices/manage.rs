use std::time::SystemTime;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use fileso_contracts::{
    DetailsResponse, DeviceDto, DeviceKind as Kind, ErrorResponse, ListResponse,
    RegisterDeviceRequest, RegisteredDevice,
};
use fileso_core::{Device, DeviceKind, DeviceName};
use fileso_middleware::{FileCaller, HttpError, JsonBody, PathParams};
use jiff::Timestamp;

use crate::config::AppState;
use crate::routes::devices::device_id;

fn device_dto(device: &Device, online: bool) -> DeviceDto {
    DeviceDto {
        id: device.id.to_string(),
        name: device.name.to_string(),
        kind: match device.kind {
            DeviceKind::Desktop => Kind::Desktop,
            DeviceKind::Laptop => Kind::Laptop,
            DeviceKind::Phone => Kind::Phone,
            DeviceKind::Server => Kind::Server,
        },
        online,
        created_at: rfc3339(device.created_at),
        seen_at: device.seen_at.map(rfc3339),
    }
}

fn rfc3339(time: SystemTime) -> String {
    Timestamp::try_from(time)
        .unwrap_or(Timestamp::MIN)
        .to_string()
}

/// The shares of a device that is online are at `/api/devices/{id}/shares`. That path,
/// `/api/devices/{id}/entries` and `/api/devices/{id}/uploads` work like the same paths without
/// the device, and answer `503` with
/// `DEVICE_OFFLINE` while the device is not connected.
#[utoipa::path(
    get,
    path = "/devices",
    tag = "devices",
    responses(
        (status = OK, description = "The registered devices, oldest first", body = ListResponse<DeviceDto>),
        (status = FORBIDDEN, description = "Not signed in", body = ErrorResponse)
    )
)]
pub async fn list(
    State(state): State<AppState>,
    FileCaller(caller): FileCaller,
) -> Result<Json<ListResponse<DeviceDto>>, HttpError> {
    let devices = state.devices.list(caller).await?;
    Ok(Json(ListResponse {
        total: devices.len() as u64,
        items: devices
            .iter()
            .map(|device| device_dto(device, state.hub.is_online(device.id)))
            .collect(),
    }))
}

#[utoipa::path(
    post,
    path = "/devices",
    tag = "devices",
    request_body = RegisterDeviceRequest,
    responses(
        (status = CREATED, description = "The device with its key, which is shown only now", body = DetailsResponse<RegisteredDevice>),
        (status = BAD_REQUEST, description = "The name is not valid", body = ErrorResponse),
        (status = FORBIDDEN, description = "Not signed in", body = ErrorResponse)
    )
)]
pub async fn register(
    State(state): State<AppState>,
    FileCaller(caller): FileCaller,
    JsonBody(input): JsonBody<RegisterDeviceRequest>,
) -> Result<(StatusCode, Json<DetailsResponse<RegisteredDevice>>), HttpError> {
    let name = DeviceName::parse(&input.name)?;
    let kind = match input.kind {
        Kind::Desktop => DeviceKind::Desktop,
        Kind::Laptop => DeviceKind::Laptop,
        Kind::Phone => DeviceKind::Phone,
        Kind::Server => DeviceKind::Server,
    };
    let (device, key) = state.devices.register(caller, name, kind).await?;
    let data = RegisteredDevice {
        device: device_dto(&device, false),
        key: key.reveal().to_owned(),
    };
    Ok((StatusCode::CREATED, Json(DetailsResponse { data })))
}

/// Disconnects the device at once and refuses its key from now on.
#[utoipa::path(
    delete,
    path = "/devices/{id}",
    tag = "devices",
    params(("id" = String, Path)),
    responses(
        (status = NO_CONTENT, description = "Removed. The files on the device stay"),
        (status = FORBIDDEN, description = "Not signed in", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such device", body = ErrorResponse)
    )
)]
pub async fn remove(
    State(state): State<AppState>,
    FileCaller(caller): FileCaller,
    PathParams(id): PathParams<String>,
) -> Result<StatusCode, HttpError> {
    let id = device_id(&id)?;
    state.devices.remove(caller, id).await?;
    state.hub.detach(id);
    Ok(StatusCode::NO_CONTENT)
}
