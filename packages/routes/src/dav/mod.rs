//! The shares over WebDAV, for file managers. See `docs/file-managers.md`.
//!
//! `dav-server` speaks the protocol. Reading and writing a file go through the code behind the
//! JSON API, so both answer and store alike.

mod file_system;

use axum::Router;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::header::{HeaderName, IF_MATCH, IF_NONE_MATCH};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use dav_server::DavHandler;
use dav_server::davpath::DavPath;
use fileso_core::{Caller, DomainError, DomainResult, EntryKind, FileService, Replace};
use fileso_middleware::{FileCaller, HttpError};

use crate::FilesState;
use crate::dav::file_system::{SharesFileSystem, place};
use crate::files::{incoming, revision, send_file, text};

const DAV: HeaderName = HeaderName::from_static("dav");
const DESTINATION: HeaderName = HeaderName::from_static("destination");

/// The routes under `state.dav`. Not to be nested, because the answers name full paths.
pub fn router<S: Clone + Send + Sync + 'static>(state: FilesState) -> Router<S> {
    let prefix = &state.dav;
    Router::new()
        .route(prefix, any(handle))
        .route(&format!("{prefix}/"), any(handle))
        .route(&format!("{prefix}/{{*path}}"), any(handle))
        .with_state(state)
}

async fn handle(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    request: Request,
) -> Result<Response, HttpError> {
    let path = path_of(&state.dav, request.uri())?;
    if needs_password(&state.files, caller, &path) {
        return Err(HttpError::status(
            StatusCode::UNAUTHORIZED,
            "Sign in to use this share.",
            "UNAUTHORIZED",
        ));
    }
    let method = request.method();
    if method == Method::GET || method == Method::HEAD {
        return send_file(&state.files, caller, &place(&path)?, request.headers()).await;
    }
    if method == Method::PUT {
        let (parts, body) = request.into_parts();
        return Ok(put(&state.files, caller, &path, &parts.headers, body).await?);
    }
    check_destination(&state.dav, &path, request.headers())?;

    let handler = DavHandler::builder()
        .strip_prefix(state.dav.to_string())
        .filesystem(SharesFileSystem::boxed(state.files))
        .build_handler();
    let response = handler.handle_guarded(request, String::new(), caller).await;
    let mut response = response.map(Body::new);
    // `dav-server` always announces locks, which this server does not have.
    if let Some(classes) = response.headers_mut().get_mut(DAV) {
        *classes = HeaderValue::from_static("1");
    }
    Ok(response)
}

/// File managers send a password only after they were asked for one. Without this, the owner could
/// not reach a private share from a network that another share is open to.
fn needs_password(files: &FileService, caller: Caller, path: &DavPath) -> bool {
    let bytes = path.as_bytes();
    let share = bytes
        .split(|byte| *byte == b'/')
        .find(|name| !name.is_empty());
    caller != Caller::Owner
        && share.is_some_and(|share| {
            let shares = files.shares(caller);
            !shares
                .iter()
                .any(|known| known.name.as_str().as_bytes() == share)
        })
}

async fn put(
    files: &FileService,
    caller: Caller,
    path: &DavPath,
    headers: &HeaderMap,
    body: Body,
) -> DomainResult<Response> {
    let target = place(path)?;
    let replace = match (text(headers, &IF_MATCH), text(headers, &IF_NONE_MATCH)) {
        (_, Some("*")) => Replace::Never,
        (Some(etag), _) if etag != "*" => revision(etag),
        _ => Replace::Always,
    };
    let is_new = match files.entry(caller, &target).await {
        Ok(entry) if entry.kind == EntryKind::Folder => {
            return Ok(StatusCode::METHOD_NOT_ALLOWED.into_response());
        }
        found => found.is_err(),
    };
    let stored = files.write(caller, &target, incoming(body), replace).await;
    Ok(match stored {
        Ok(_) if is_new => StatusCode::CREATED.into_response(),
        Ok(_) => StatusCode::NO_CONTENT.into_response(),
        // The words of WebDAV for a missing parent folder and a failed condition.
        Err(DomainError::EntityNotFound { .. }) => StatusCode::CONFLICT.into_response(),
        Err(error) if matches!(error.code(), "ENTRY_EXISTS" | "ENTRY_CHANGED") => {
            StatusCode::PRECONDITION_FAILED.into_response()
        }
        Err(error) if error.code() == "STORAGE_FULL" => {
            StatusCode::INSUFFICIENT_STORAGE.into_response()
        }
        Err(error) => return Err(error),
    })
}

fn path_of(prefix: &str, uri: &Uri) -> DomainResult<DavPath> {
    let invalid = |_| DomainError::validation("The path is not valid.").with_field("path");
    let mut path = DavPath::from_uri(uri).map_err(invalid)?;
    if uri.path() == prefix {
        return DavPath::new("/").map_err(invalid);
    }
    path.set_prefix(prefix).map_err(invalid)?;
    Ok(path)
}

/// Replacing a folder deletes it first. When the source is inside, nothing would be left to copy.
fn check_destination(prefix: &str, source: &DavPath, headers: &HeaderMap) -> DomainResult<()> {
    let Some(destination) = text(headers, &DESTINATION) else {
        return Ok(());
    };
    let destination = destination
        .parse()
        .map_err(|_| DomainError::validation("The destination is not valid."))?;
    let (source, target) = (place(source)?, place(&path_of(prefix, &destination)?)?);
    if source.share == target.share && source.path.is_within(&target.path) {
        return Err(DomainError::forbidden(
            "The destination must not contain the source.",
        ));
    }
    Ok(())
}
