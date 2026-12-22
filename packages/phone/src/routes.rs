use std::sync::Arc;

use axum::extract::{OriginalUri, RawPathParams, Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{any, get, post, put};
use axum::{Extension, Json, Router};
use fileso_contracts::{
    ConnectionDto, ConnectionRequest, DetailsResponse, FoundEntry, Group, GroupSummary,
    ListResponse, PasswordRequest, SettleTransferRequest, Sharing, SharingStatus,
    StartTransferRequest, StorageDto, TransferDto,
};
use fileso_core::{Caller, PaginationOptions};
use fileso_middleware::{
    FileCaller, HttpError, JsonBody, PathParams, QueryParams, catch_panics, method_not_allowed,
    not_found,
};
use fileso_routes::{FilesState, quick, transfers};
use serde::Deserialize;

use crate::connections::Connections;
use crate::library::Library;
use crate::sharing::SharingService;
use crate::transfers::Queue;

const MAX_LIMIT: u32 = 1000;

/// The files of the phone and of everything it is connected to.
pub fn files(state: FilesState, library: Arc<Library>, connections: Arc<Connections>) -> Router {
    let (files, _) = quick().merge(transfers()).split_for_parts();
    let own = Router::new()
        .route("/storages", get(storages))
        .route("/library", get(summary))
        .route("/library/{group}", get(list))
        .with_state(library);
    let devices = Router::new()
        .route("/devices/{device}/{*path}", any(forward))
        .with_state(connections);
    let api = state.api.clone();
    let routes = files.with_state(state).merge(own).merge(devices);
    Router::new()
        .nest(&api, routes)
        // The secret in the address already proved who asks.
        .layer(Extension(FileCaller(Caller::Owner)))
}

#[derive(Clone)]
pub struct Managed {
    pub connections: Arc<Connections>,
    pub transfers: Arc<Queue>,
    pub sharing: Arc<SharingService>,
}

/// What the person sets up, next to [`files`].
pub fn managed(api: &str, state: Managed) -> Router {
    let routes = Router::new()
        .route("/connections", get(list_connections).post(connect))
        .route("/connections/{id}", put(reconnect).delete(disconnect))
        .route("/connections/{id}/password", put(unlock))
        .route(
            "/transfers",
            get(list_transfers).post(start).delete(clear_finished),
        )
        .route("/transfers/{id}", axum::routing::delete(cancel))
        .route("/transfers/{id}/pause", post(pause))
        .route("/transfers/{id}/resume", post(resume))
        .route("/transfers/{id}/settle", post(settle))
        .route("/sharing", get(sharing).put(share))
        .with_state(state);
    Router::new()
        .nest(api, routes)
        .method_not_allowed_fallback(method_not_allowed)
        .fallback(not_found)
        .layer(catch_panics())
}

async fn forward(
    State(connections): State<Arc<Connections>>,
    path: RawPathParams,
    OriginalUri(original): OriginalUri,
    request: Request,
) -> Result<Response, HttpError> {
    let device = path.iter().find(|(name, _)| *name == "device");
    let device = device.map_or("", |(_, device)| device).to_owned();
    Ok(connections.forward(&device, original, request).await?)
}

async fn list_connections(State(state): State<Managed>) -> Json<ListResponse<ConnectionDto>> {
    Json(all(state.connections.list()))
}

async fn connect(
    State(state): State<Managed>,
    JsonBody(input): JsonBody<ConnectionRequest>,
) -> Result<(StatusCode, Json<DetailsResponse<ConnectionDto>>), HttpError> {
    let data = state.connections.add(input).await?;
    Ok((StatusCode::CREATED, Json(DetailsResponse { data })))
}

async fn reconnect(
    State(state): State<Managed>,
    PathParams(id): PathParams<String>,
    JsonBody(input): JsonBody<ConnectionRequest>,
) -> Result<Json<DetailsResponse<ConnectionDto>>, HttpError> {
    let data = state.connections.change(&id, input).await?;
    state.sharing.restart().await?;
    Ok(Json(DetailsResponse { data }))
}

async fn unlock(
    State(state): State<Managed>,
    PathParams(id): PathParams<String>,
    JsonBody(input): JsonBody<PasswordRequest>,
) -> Result<Json<DetailsResponse<ConnectionDto>>, HttpError> {
    let data = state.connections.unlock(&id, input.password).await?;
    Ok(Json(DetailsResponse { data }))
}

async fn disconnect(
    State(state): State<Managed>,
    PathParams(id): PathParams<String>,
) -> Result<StatusCode, HttpError> {
    state.sharing.forget(&id).await?;
    state.connections.remove(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The oldest first.
async fn list_transfers(State(state): State<Managed>) -> Json<ListResponse<TransferDto>> {
    Json(all(state.transfers.list()))
}

async fn start(
    State(state): State<Managed>,
    JsonBody(input): JsonBody<StartTransferRequest>,
) -> Result<(StatusCode, Json<DetailsResponse<TransferDto>>), HttpError> {
    let data = state.transfers.add(input).await?;
    Ok((StatusCode::CREATED, Json(DetailsResponse { data })))
}

async fn pause(
    State(state): State<Managed>,
    PathParams(id): PathParams<String>,
) -> Result<StatusCode, HttpError> {
    state.transfers.pause(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn resume(
    State(state): State<Managed>,
    PathParams(id): PathParams<String>,
) -> Result<StatusCode, HttpError> {
    state.transfers.resume(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn settle(
    State(state): State<Managed>,
    PathParams(id): PathParams<String>,
    JsonBody(input): JsonBody<SettleTransferRequest>,
) -> Result<StatusCode, HttpError> {
    state.transfers.settle(&id, input.overwrite).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Files that already arrived stay where they are.
async fn cancel(
    State(state): State<Managed>,
    PathParams(id): PathParams<String>,
) -> Result<StatusCode, HttpError> {
    state.transfers.cancel(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn clear_finished(State(state): State<Managed>) -> StatusCode {
    state.transfers.clear_finished().await;
    StatusCode::NO_CONTENT
}

async fn sharing(State(state): State<Managed>) -> Json<DetailsResponse<SharingStatus>> {
    let data = state.sharing.status().await;
    Json(DetailsResponse { data })
}

async fn share(
    State(state): State<Managed>,
    JsonBody(input): JsonBody<Sharing>,
) -> Result<Json<DetailsResponse<SharingStatus>>, HttpError> {
    let data = state.sharing.change(input).await?;
    Ok(Json(DetailsResponse { data }))
}

async fn storages(State(library): State<Arc<Library>>) -> Json<ListResponse<StorageDto>> {
    Json(all(library.storages()))
}

/// Looks through the storages again.
async fn summary(
    State(library): State<Arc<Library>>,
) -> Result<Json<ListResponse<GroupSummary>>, HttpError> {
    Ok(Json(all(library.summary().await?)))
}

#[derive(Deserialize)]
struct GroupQuery {
    /// Part of the name.
    #[serde(default)]
    text: String,
    #[serde(default)]
    offset: u32,
    limit: Option<u32>,
}

/// Goes by the last [`summary`], so pages fit together.
async fn list(
    State(library): State<Arc<Library>>,
    PathParams(group): PathParams<Group>,
    QueryParams(query): QueryParams<GroupQuery>,
) -> Result<Json<ListResponse<FoundEntry>>, HttpError> {
    let page = PaginationOptions {
        limit: query.limit.unwrap_or(MAX_LIMIT).clamp(1, MAX_LIMIT),
        offset: query.offset,
    };
    Ok(Json(library.list(group, &query.text, page).await?))
}

fn all<T>(items: Vec<T>) -> ListResponse<T> {
    let total = items.len() as u64;
    ListResponse { items, total }
}
