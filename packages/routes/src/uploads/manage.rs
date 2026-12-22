use axum::Json;
use axum::extract::State;
use fileso_contracts::{
    DetailsResponse, ErrorResponse, FinishUploadRequest, ListResponse, UploadDto, UploadProblem,
    UploadStatus,
};
use fileso_core::{EntryPath, Place, Upload, UploadState};
use fileso_middleware::{FileCaller, HttpError, JsonBody, PathParams};
use jiff::Timestamp;

use crate::FilesState;
use crate::files::replace;
use crate::uploads::upload_id;

fn upload_dto(upload: &Upload) -> UploadDto {
    let (status, problem) = match &upload.state {
        UploadState::Receiving => (UploadStatus::Receiving, None),
        UploadState::Finished => (UploadStatus::Finished, None),
        UploadState::Blocked { code, message } => {
            let problem = UploadProblem {
                code: code.clone(),
                message: message.clone(),
            };
            (UploadStatus::Blocked, Some(problem))
        }
    };
    UploadDto {
        id: upload.id().to_string(),
        share: upload.target.share.to_string(),
        path: upload.target.path.to_string(),
        size: upload.size,
        received: upload.received,
        status,
        problem,
        expires_at: Timestamp::try_from(upload.expires_at)
            .unwrap_or(Timestamp::MAX)
            .to_string(),
    }
}

#[utoipa::path(
    get,
    path = "/uploads",
    tag = "uploads",
    responses(
        (status = OK, description = "Unfinished and recently finished uploads, newest first. Without an account, only those from the caller's address", body = ListResponse<UploadDto>)
    )
)]
pub async fn list(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
) -> Result<Json<ListResponse<UploadDto>>, HttpError> {
    let uploads = state.uploads.list(caller).await?;
    Ok(Json(ListResponse {
        total: uploads.len() as u64,
        items: uploads.iter().map(upload_dto).collect(),
    }))
}

/// Unlike `HEAD`, does not disturb a request that is sending.
#[utoipa::path(
    get,
    path = "/uploads/{id}",
    tag = "uploads",
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "One upload", body = DetailsResponse<UploadDto>),
        (status = NOT_FOUND, description = "No such upload", body = ErrorResponse)
    )
)]
pub async fn details(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    PathParams(id): PathParams<String>,
) -> Result<Json<DetailsResponse<UploadDto>>, HttpError> {
    let upload = state.uploads.find(caller, upload_id(&id)?).await?;
    Ok(Json(DetailsResponse {
        data: upload_dto(&upload),
    }))
}

#[utoipa::path(
    post,
    path = "/uploads/{id}/finish",
    tag = "uploads",
    params(("id" = String, Path)),
    request_body = FinishUploadRequest,
    responses(
        (status = OK, description = "The file is stored", body = DetailsResponse<UploadDto>),
        (status = NOT_FOUND, description = "No such upload", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "The upload is not blocked, or this name does not work either", body = ErrorResponse)
    )
)]
pub async fn finish(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    PathParams(id): PathParams<String>,
    JsonBody(input): JsonBody<FinishUploadRequest>,
) -> Result<Json<DetailsResponse<UploadDto>>, HttpError> {
    let id = upload_id(&id)?;
    let share = state.uploads.find(caller, id).await?.target.share;
    let target = Place::new(share, EntryPath::parse(&input.path)?);
    let upload = state
        .uploads
        .finish(caller, id, target, replace(input.overwrite))
        .await?;
    Ok(Json(DetailsResponse {
        data: upload_dto(&upload),
    }))
}
