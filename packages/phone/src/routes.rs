use std::sync::Arc;

use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Extension, Json, Router};
use fileso_contracts::{FoundEntry, Group, GroupSummary, ListResponse, StorageDto};
use fileso_core::{Caller, PaginationOptions};
use fileso_middleware::{FileCaller, HttpError, QueryInput, not_found};
use fileso_routes::{FilesState, quick, transfers};
use serde::Deserialize;

use crate::library::Library;

const MAX_LIMIT: u32 = 1000;

#[derive(Clone)]
pub struct PhoneState {
    pub library: Arc<Library>,
    pub files: FilesState,
}

pub fn router(state: PhoneState) -> Router {
    let (files, _) = quick().merge(transfers()).split_for_parts();
    let own = Router::new()
        .route("/storages", get(storages))
        .route("/library", get(summary))
        .route("/library/{group}", get(list))
        .with_state(state.library);
    let api = files.with_state(state.files.clone()).merge(own);
    Router::new()
        .nest(&state.files.api, api)
        .fallback(not_found)
        // The secret in the address already proved who asks.
        .layer(Extension(FileCaller(Caller::Owner)))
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
    Path(group): Path<Group>,
    QueryInput(query): QueryInput<GroupQuery>,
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
