use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use fileso_contracts::{
    CopyResult, CreateFolderRequest, DetailsResponse, DiskDto, EntryDto, ErrorResponse,
    ListResponse, SearchResult, ShareDto, TransferRequest,
};
use fileso_core::{Entry, EntryKind, PaginationOptions, Place};
use fileso_middleware::{FileCaller, HttpError, JsonBody, PathParams, QueryParams};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::FilesState;
use crate::files::serializer::{entry_dto, share_dto};
use crate::files::{place, replace};

const DEFAULT_LIMIT: u32 = 200;
const MAX_LIMIT: u32 = 1000;
const MOST_FOUND: usize = 500;

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct PathQuery {
    /// Names joined with `/`, relative to the share. Empty for the share itself.
    #[serde(default)]
    path: String,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListQuery {
    /// Names joined with `/`, relative to the share. Empty for the share itself.
    #[serde(default)]
    path: String,
    /// 1 to 1000, 200 by default.
    limit: Option<u32>,
    offset: Option<u32>,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct SearchQuery {
    /// Words that all have to be in the name, in any order and case.
    text: String,
    /// The folder to search, relative to the share. Empty for the whole share.
    #[serde(default)]
    path: String,
    /// Also look at names that start with a dot.
    #[serde(default)]
    hidden: bool,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DeleteQuery {
    path: String,
    /// Also delete what is in the folder.
    #[serde(default)]
    recursive: bool,
}

#[utoipa::path(
    get,
    path = "/shares",
    tag = "files",
    responses(
        (status = OK, description = "The shares the caller may use", body = ListResponse<ShareDto>),
        (status = UNAUTHORIZED, description = "Not signed in", body = ErrorResponse)
    )
)]
pub async fn shares(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
) -> Json<ListResponse<ShareDto>> {
    let items: Vec<_> = state.files.shares(caller).iter().map(share_dto).collect();
    let total = items.len() as u64;
    Json(ListResponse { items, total })
}

#[utoipa::path(
    get,
    path = "/shares/{share}/entries",
    tag = "files",
    params(("share" = String, Path), ListQuery),
    responses(
        (status = OK, description = "What a folder holds: folders first, then by name", body = ListResponse<EntryDto>),
        (status = NOT_FOUND, description = "No such share or folder", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "Not a folder", body = ErrorResponse)
    )
)]
pub async fn list(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    PathParams(share): PathParams<String>,
    QueryParams(query): QueryParams<ListQuery>,
) -> Result<Json<ListResponse<EntryDto>>, HttpError> {
    let page = PaginationOptions {
        limit: query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT),
        offset: query.offset.unwrap_or(0),
    };
    let folder = place(&share, &query.path)?;
    let result = state.files.list(caller, &folder, page).await?;
    let is_folder = |entry: &&Entry| entry.kind == EntryKind::Folder;
    let folders = result.items.iter().filter(is_folder);
    let folders = folders.map(|entry| Place::new(folder.share.clone(), entry.path.clone()));
    let mut counts = state
        .files
        .count(caller, folders.collect())
        .await?
        .into_iter();
    let items = result.items.iter().map(|entry| EntryDto {
        items: is_folder(&entry).then(|| counts.next()).flatten().flatten(),
        ..entry_dto(entry)
    });
    Ok(Json(ListResponse {
        items: items.collect(),
        total: result.total,
    }))
}

#[utoipa::path(
    get,
    path = "/shares/{share}/search",
    tag = "files",
    params(("share" = String, Path), SearchQuery),
    responses(
        (status = OK, description = "Files and folders by name, 500 at most", body = DetailsResponse<SearchResult>),
        (status = BAD_REQUEST, description = "Nothing to look for", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such share or folder", body = ErrorResponse)
    )
)]
pub async fn search(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    PathParams(share): PathParams<String>,
    QueryParams(query): QueryParams<SearchQuery>,
) -> Result<Json<DetailsResponse<SearchResult>>, HttpError> {
    let folder = place(&share, &query.path)?;
    let found = state
        .files
        .search(caller, &folder, &query.text, query.hidden, MOST_FOUND)
        .await?;
    Ok(Json(DetailsResponse {
        data: SearchResult {
            items: found.entries.iter().map(entry_dto).collect(),
            complete: found.is_complete,
        },
    }))
}

#[utoipa::path(
    get,
    path = "/disks",
    tag = "files",
    responses(
        (status = OK, description = "The disks behind the shares the caller may use", body = ListResponse<DiskDto>)
    )
)]
pub async fn disks(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
) -> Json<ListResponse<DiskDto>> {
    let disks = state.files.disks(caller).await;
    let items: Vec<_> = disks
        .iter()
        .map(|shared| DiskDto {
            shares: shared.shares.iter().map(ToString::to_string).collect(),
            size: shared.disk.size,
            free: shared.disk.free,
        })
        .collect();
    let total = items.len() as u64;
    Json(ListResponse { items, total })
}

#[utoipa::path(
    get,
    path = "/shares/{share}/entry",
    tag = "files",
    params(("share" = String, Path), PathQuery),
    responses(
        (status = OK, description = "One file or folder", body = DetailsResponse<EntryDto>),
        (status = NOT_FOUND, description = "No such share or entry", body = ErrorResponse)
    )
)]
pub async fn details(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    PathParams(share): PathParams<String>,
    QueryParams(query): QueryParams<PathQuery>,
) -> Result<Json<DetailsResponse<EntryDto>>, HttpError> {
    let place = place(&share, &query.path)?;
    let entry = state.files.entry(caller, &place).await?;
    Ok(Json(DetailsResponse {
        data: entry_dto(&entry),
    }))
}

#[utoipa::path(
    delete,
    path = "/shares/{share}/entry",
    tag = "files",
    params(("share" = String, Path), DeleteQuery),
    responses(
        (status = NO_CONTENT, description = "Deleted. A link is deleted, not what it points to"),
        (status = FORBIDDEN, description = "The share is read-only", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such share or entry", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "The folder is not empty", body = ErrorResponse)
    )
)]
pub async fn delete(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    PathParams(share): PathParams<String>,
    QueryParams(query): QueryParams<DeleteQuery>,
) -> Result<StatusCode, HttpError> {
    let place = place(&share, &query.path)?;
    state.files.delete(caller, &place, query.recursive).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/shares/{share}/folders",
    tag = "files",
    params(("share" = String, Path)),
    request_body = CreateFolderRequest,
    responses(
        (status = CREATED, description = "The new folder", body = DetailsResponse<EntryDto>),
        (status = FORBIDDEN, description = "The share is read-only", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such share or parent folder", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "The name is taken", body = ErrorResponse)
    )
)]
pub async fn create_folder(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    PathParams(share): PathParams<String>,
    JsonBody(input): JsonBody<CreateFolderRequest>,
) -> Result<(StatusCode, Json<DetailsResponse<EntryDto>>), HttpError> {
    let place = place(&share, &input.path)?;
    let entry = state.files.create_folder(caller, &place).await?;
    let body = DetailsResponse {
        data: entry_dto(&entry),
    };
    Ok((StatusCode::CREATED, Json(body)))
}

#[utoipa::path(
    post,
    path = "/entries/copy",
    tag = "files",
    request_body = TransferRequest,
    responses(
        (status = OK, description = "The copy, complete and on disk", body = DetailsResponse<CopyResult>),
        (status = FORBIDDEN, description = "The target share is read-only", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such share, entry or target folder", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "The target is taken", body = ErrorResponse)
    )
)]
pub async fn copy(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    JsonBody(input): JsonBody<TransferRequest>,
) -> Result<Json<DetailsResponse<CopyResult>>, HttpError> {
    let source = place(&input.source.share, &input.source.path)?;
    let target = place(&input.target.share, &input.target.path)?;
    let copied = state
        .files
        .copy(caller, &source, &target, replace(input.overwrite))
        .await?;
    Ok(Json(DetailsResponse {
        data: CopyResult {
            entry: entry_dto(&copied.entry),
            skipped: copied.skipped,
        },
    }))
}

#[utoipa::path(
    post,
    path = "/entries/move",
    tag = "files",
    request_body = TransferRequest,
    responses(
        (status = OK, description = "The entry at its new path", body = DetailsResponse<EntryDto>),
        (status = FORBIDDEN, description = "One of the shares is read-only", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such share, entry or target folder", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "The target is taken", body = ErrorResponse)
    )
)]
pub async fn rename(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    JsonBody(input): JsonBody<TransferRequest>,
) -> Result<Json<DetailsResponse<EntryDto>>, HttpError> {
    let source = place(&input.source.share, &input.source.path)?;
    let target = place(&input.target.share, &input.target.path)?;
    let entry = state
        .files
        .rename(caller, &source, &target, replace(input.overwrite))
        .await?;
    Ok(Json(DetailsResponse {
        data: entry_dto(&entry),
    }))
}
