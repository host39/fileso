//! The tus 1.0 protocol (<https://tus.io/protocols/resumable-upload>) with its creation,
//! expiration and termination extensions.

use std::collections::HashMap;
use std::time::SystemTime;

use axum::body::Body;
use axum::extract::State;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, LOCATION};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use fileso_contracts::ErrorResponse;
use fileso_core::{DomainError, DomainResult, NewUpload, Replace, Upload, UploadService};
use fileso_middleware::{FileCaller, HttpError, PathParams};
use jiff::Timestamp;
use jiff::fmt::rfc2822;

use crate::FilesState;
use crate::files::{incoming, place, text};
use crate::uploads::upload_id;

const VERSION: &str = "1.0.0";
const TUS_RESUMABLE: HeaderName = HeaderName::from_static("tus-resumable");
const UPLOAD_EXPIRES: HeaderName = HeaderName::from_static("upload-expires");
const UPLOAD_LENGTH: HeaderName = HeaderName::from_static("upload-length");
const UPLOAD_METADATA: HeaderName = HeaderName::from_static("upload-metadata");
const UPLOAD_OFFSET: HeaderName = HeaderName::from_static("upload-offset");
const PART_TYPE: &str = "application/offset+octet-stream";

type Answer = Result<(StatusCode, HeaderMap), HttpError>;

/// `Upload-Metadata` holds `share` and `path`, and optionally `overwrite` (`true`) with a
/// `revision` that the file must still have. Other keys are ignored.
#[utoipa::path(
    post,
    path = "/uploads",
    tag = "uploads",
    params(
        ("Tus-Resumable" = String, Header, description = "`1.0.0`"),
        ("Upload-Length" = u64, Header, description = "Bytes of the whole file"),
        ("Upload-Metadata" = String, Header, description = "Pairs of a key and a Base64 value, separated by commas")
    ),
    responses(
        (status = CREATED, description = "Send the file to `Location` with `PATCH`"),
        (status = FORBIDDEN, description = "The share is read-only", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such share or parent folder", body = ErrorResponse),
        (status = PRECONDITION_FAILED, description = "Another version of tus", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "The name is taken, the file changed, or the disk is too full", body = ErrorResponse)
    )
)]
pub async fn create(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    headers: HeaderMap,
) -> Answer {
    check_version(&headers)?;
    let size = number(&headers, &UPLOAD_LENGTH)?;
    let metadata = metadata(text(&headers, &UPLOAD_METADATA).unwrap_or_default())?;
    let value = |key: &str| metadata.get(key).map(String::as_str);
    let replace = match (value("overwrite") == Some("true"), value("revision")) {
        (true, Some(revision)) => Replace::Revision(revision.to_owned()),
        (true, None) => Replace::Always,
        (false, _) => Replace::Never,
    };
    let target = place(
        value("share").unwrap_or_default(),
        value("path").unwrap_or_default(),
    )?;
    let new = NewUpload {
        target,
        size,
        replace,
    };
    let upload = state.uploads.create(caller, new).await?;
    let mut answer = progress(&upload);
    let location = HeaderValue::from_str(&format!("{}/uploads/{}", state.api, upload.id()))
        .map_err(|error| DomainError::internal("routes.uploads.location.invalid", error))?;
    answer.insert(LOCATION, location);
    Ok((StatusCode::CREATED, answer))
}

/// Where to go on after an interruption. Ends another request that is still sending this upload.
#[utoipa::path(
    head,
    path = "/uploads/{id}",
    tag = "uploads",
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "`Upload-Offset` is the next byte to send, or the length once the file is stored"),
        (status = NOT_FOUND, description = "No such upload. Start again"),
        (status = UNPROCESSABLE_ENTITY, description = "The upload is blocked. `GET` says why")
    )
)]
pub async fn offset(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    PathParams(id): PathParams<String>,
    headers: HeaderMap,
) -> Answer {
    check_version(&headers)?;
    let upload = state.uploads.resume(caller, upload_id(&id)?).await?;
    let mut answer = progress(&upload);
    answer.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok((StatusCode::OK, answer))
}

/// Adds bytes. The request that brings the last one answers once the file is stored.
#[utoipa::path(
    patch,
    path = "/uploads/{id}",
    tag = "uploads",
    params(
        ("id" = String, Path),
        ("Tus-Resumable" = String, Header, description = "`1.0.0`"),
        ("Upload-Offset" = u64, Header, description = "Where the body starts in the file")
    ),
    request_body(content = Vec<u8>, content_type = "application/offset+octet-stream"),
    responses(
        (status = NO_CONTENT, description = "`Upload-Offset` is the next byte to send"),
        (status = BAD_REQUEST, description = "The upload stopped early. What arrived is kept", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such upload. Start again", body = ErrorResponse),
        (status = CONFLICT, description = "The upload continues at another offset", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "Every byte arrived, but the file could not be stored. `GET` says why", body = ErrorResponse)
    )
)]
pub async fn append(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    PathParams(id): PathParams<String>,
    headers: HeaderMap,
    body: Body,
) -> Answer {
    check_version(&headers)?;
    if text(&headers, &CONTENT_TYPE) != Some(PART_TYPE) {
        return Err(HttpError::status(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "The content type must be application/offset+octet-stream.",
            "UNSUPPORTED_MEDIA_TYPE",
        ));
    }
    let id = upload_id(&id)?;
    let offset = number(&headers, &UPLOAD_OFFSET)?;
    // The server drops this handler when the connection breaks. The task goes on and records what
    // arrived until then.
    let received = tokio::spawn(async move {
        let content = incoming(body);
        state.uploads.append(caller, id, offset, content).await
    });
    let upload = received
        .await
        .map_err(|error| DomainError::internal("routes.uploads.append.failed", error))?
        .map_err(|error| match error {
            DomainError::BusinessRule {
                ref message,
                ref rule_code,
                ..
            } if rule_code == UploadService::WRONG_OFFSET => {
                HttpError::status(StatusCode::CONFLICT, message, rule_code)
            }
            error => error.into(),
        })?;
    Ok((StatusCode::NO_CONTENT, progress(&upload)))
}

/// Gives up on the upload and deletes what arrived. A file that is already stored stays.
#[utoipa::path(
    delete,
    path = "/uploads/{id}",
    tag = "uploads",
    params(("id" = String, Path)),
    responses(
        (status = NO_CONTENT, description = "Deleted"),
        (status = NOT_FOUND, description = "No such upload", body = ErrorResponse)
    )
)]
pub async fn cancel(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    PathParams(id): PathParams<String>,
    headers: HeaderMap,
) -> Answer {
    check_version(&headers)?;
    state.uploads.cancel(caller, upload_id(&id)?).await?;
    Ok((StatusCode::NO_CONTENT, resumable()))
}

fn check_version(headers: &HeaderMap) -> Result<(), HttpError> {
    match text(headers, &TUS_RESUMABLE) {
        None | Some(VERSION) => Ok(()),
        Some(_) => Err(HttpError::status(
            StatusCode::PRECONDITION_FAILED,
            "Only tus 1.0.0 is supported.",
            "TUS_VERSION_UNSUPPORTED",
        )),
    }
}

fn resumable() -> HeaderMap {
    HeaderMap::from_iter([(TUS_RESUMABLE, HeaderValue::from_static(VERSION))])
}

fn progress(upload: &Upload) -> HeaderMap {
    let mut headers = resumable();
    headers.insert(UPLOAD_OFFSET, upload.received.into());
    headers.insert(UPLOAD_LENGTH, upload.size.into());
    if let Some(expires) = http_date(upload.expires_at) {
        headers.insert(UPLOAD_EXPIRES, expires);
    }
    headers
}

fn http_date(time: SystemTime) -> Option<HeaderValue> {
    let time = Timestamp::try_from(time).ok()?;
    let text = rfc2822::DateTimePrinter::new()
        .timestamp_to_rfc9110_string(&time)
        .ok()?;
    HeaderValue::from_str(&text).ok()
}

fn number(headers: &HeaderMap, name: &HeaderName) -> DomainResult<u64> {
    text(headers, name)
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| DomainError::validation(format!("The header {name} must be a number.")))
}

/// `key value,key value`, each value in Base64. A key alone has an empty value.
fn metadata(header: &str) -> DomainResult<HashMap<String, String>> {
    header
        .split(',')
        .map(str::trim)
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once(' ').unwrap_or((pair, ""));
            let value = BASE64_STANDARD
                .decode(value.trim())
                .ok()
                .and_then(|bytes| String::from_utf8(bytes).ok())
                .ok_or_else(|| {
                    DomainError::validation(format!("The metadata '{key}' is not Base64 text."))
                })?;
            Ok((key.to_owned(), value))
        })
        .collect()
}
