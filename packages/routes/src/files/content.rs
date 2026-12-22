use std::io;
use std::ops::Range;
use std::time::Duration;

use axum::Json;
use axum::body::Body;
use axum::extract::State;
use axum::http::header::{
    ACCEPT_RANGES, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_RANGE, CONTENT_TYPE,
    ETAG, IF_MATCH, IF_NONE_MATCH, IF_RANGE, RANGE,
};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use fileso_contracts::{DetailsResponse, EntryDto, ErrorResponse};
use fileso_core::{ByteStream, Caller, DomainError, Entry, FileService, Place, Replace};
use fileso_middleware::{FileCaller, HttpError, PathParams, QueryParams};
use futures_util::{StreamExt, TryStreamExt, stream};
use serde::Deserialize;
use utoipa::IntoParams;

use crate::FilesState;
use crate::files::place;
use crate::files::serializer::entry_dto;

/// How long an upload may send nothing before the server gives up on it.
const IDLE_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct DownloadQuery {
    path: String,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct UploadQuery {
    path: String,
    /// Replace a file that is already there. With `If-Match`, only while it has that revision.
    #[serde(default)]
    overwrite: bool,
}

/// One range per request. Resume an interrupted download with `Range: bytes=<received>-` and
/// `If-Range: <the ETag of the first answer>`: a file that changed meanwhile is sent again in full.
#[utoipa::path(
    get,
    path = "/shares/{share}/content",
    tag = "files",
    params(("share" = String, Path), DownloadQuery),
    responses(
        (status = OK, description = "The whole file", body = Vec<u8>, content_type = "application/octet-stream"),
        (status = PARTIAL_CONTENT, description = "The requested range", body = Vec<u8>, content_type = "application/octet-stream"),
        (status = NOT_MODIFIED, description = "The file still has the ETag in `If-None-Match`"),
        (status = NOT_FOUND, description = "No such share or file", body = ErrorResponse),
        (status = RANGE_NOT_SATISFIABLE, description = "The range starts after the end of the file", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "Not a file", body = ErrorResponse)
    )
)]
pub async fn download(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    PathParams(share): PathParams<String>,
    QueryParams(query): QueryParams<DownloadQuery>,
    headers: HeaderMap,
) -> Result<Response, HttpError> {
    let place = place(&share, &query.path)?;
    send_file(&state.files, caller, &place, &headers).await
}

/// Answers the conditions and the range in `headers`.
pub async fn send_file(
    files: &FileService,
    caller: Caller,
    place: &Place,
    headers: &HeaderMap,
) -> Result<Response, HttpError> {
    let file = files.open(caller, place).await?;
    let entry = file.entry();
    let size = entry.size;
    let etag = etag(entry);
    let mut common = vec![
        (ETAG, etag.clone()),
        (ACCEPT_RANGES, "bytes".to_owned()),
        // The browser may keep a copy but asks before each use, so lost access counts at once.
        (CACHE_CONTROL, "private, no-cache".to_owned()),
    ];

    if text(headers, &IF_NONE_MATCH).is_some_and(|known| names_etag(known, &etag)) {
        return answer(StatusCode::NOT_MODIFIED, common, Body::empty());
    }

    // An `If-Range` that no longer matches asks for the whole file.
    let is_current = text(headers, &IF_RANGE).is_none_or(|expected| expected == etag);
    let requested = text(headers, &RANGE)
        .filter(|_| is_current)
        .map_or(Requested::Whole, |range| parse_range(range, size));

    let (status, range) = match requested {
        Requested::Whole => (StatusCode::OK, 0..size),
        Requested::Part(range) => {
            let last = range.end - 1;
            common.push((
                CONTENT_RANGE,
                format!("bytes {}-{last}/{size}", range.start),
            ));
            (StatusCode::PARTIAL_CONTENT, range)
        }
        Requested::Outside => {
            let body = ErrorResponse::new(
                "The range starts after the end of the file.",
                "RANGE_NOT_SATISFIABLE",
            );
            let headers = [(CONTENT_RANGE, format!("bytes */{size}"))];
            let status = StatusCode::RANGE_NOT_SATISFIABLE;
            return Ok((status, headers, Json(body)).into_response());
        }
    };

    let name = entry.path.name();
    let kind = mime_guess::from_path(name).first_or_octet_stream();
    common.push((CONTENT_TYPE, kind.to_string()));
    common.push((CONTENT_LENGTH, (range.end - range.start).to_string()));
    common.push((CONTENT_DISPOSITION, attachment(name)));
    answer(status, common, Body::from_stream(file.read(range)))
}

/// Uploads a file in one request. It appears under its name only once it is complete. The parent
/// folder must exist.
#[utoipa::path(
    put,
    path = "/shares/{share}/content",
    tag = "files",
    params(("share" = String, Path), UploadQuery),
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses(
        (status = OK, description = "The stored file", body = DetailsResponse<EntryDto>),
        (status = BAD_REQUEST, description = "The upload stopped early. Nothing changed", body = ErrorResponse),
        (status = FORBIDDEN, description = "The share is read-only", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such share or parent folder", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "The name is taken, the file changed, or the disk is full", body = ErrorResponse)
    )
)]
pub async fn upload(
    State(state): State<FilesState>,
    FileCaller(caller): FileCaller,
    PathParams(share): PathParams<String>,
    QueryParams(query): QueryParams<UploadQuery>,
    headers: HeaderMap,
    body: Body,
) -> Result<Json<DetailsResponse<EntryDto>>, HttpError> {
    let place = place(&share, &query.path)?;
    let replace = match (query.overwrite, text(&headers, &IF_MATCH)) {
        (true, Some(etag)) => revision(etag),
        (true, None) => Replace::Always,
        (false, _) => Replace::Never,
    };
    let entry = state
        .files
        .write(caller, &place, incoming(body), replace)
        .await?;
    Ok(Json(DetailsResponse {
        data: entry_dto(&entry),
    }))
}

/// The body of an upload. Any way it can break off counts as an interrupted upload.
pub fn incoming(body: Body) -> ByteStream {
    let chunks = body
        .into_data_stream()
        .map_err(|error| io::Error::new(io::ErrorKind::UnexpectedEof, error));
    let timed = stream::unfold(Box::pin(chunks), |mut chunks| async move {
        match tokio::time::timeout(IDLE_TIMEOUT, chunks.next()).await {
            Ok(chunk) => chunk.map(|chunk| (chunk, chunks)),
            Err(_) => Some((Err(io::ErrorKind::TimedOut.into()), chunks)),
        }
    });
    Box::pin(timed)
}

fn answer(
    status: StatusCode,
    headers: Vec<(HeaderName, String)>,
    body: Body,
) -> Result<Response, HttpError> {
    let mut response = (status, body).into_response();
    for (name, value) in headers {
        let value = HeaderValue::from_str(&value)
            .map_err(|error| DomainError::internal("routes.files.header.invalid", error))?;
        response.headers_mut().insert(name, value);
    }
    Ok(response)
}

pub fn text<'a>(headers: &'a HeaderMap, name: &HeaderName) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

/// Reads an `If-Match` header with one `ETag`.
pub fn revision(etag: &str) -> Replace {
    Replace::Revision(etag.trim_matches('"').to_owned())
}

fn etag(entry: &Entry) -> String {
    format!("\"{}\"", entry.revision)
}

/// Whether an `If-None-Match` list names `etag`. The weak form counts here.
fn names_etag(list: &str, etag: &str) -> bool {
    list.split(',')
        .map(str::trim)
        .any(|known| known == "*" || known.strip_prefix("W/").unwrap_or(known) == etag)
}

/// Always a download, never a page: an uploaded HTML file must not run on this origin.
fn attachment(name: &str) -> String {
    format!("attachment; filename*=UTF-8''{}", percent_encode(name))
}

/// Encodes everything but the characters that mean the same in every part of an address.
pub fn percent_encode(text: &str) -> String {
    text.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

#[derive(Debug, Eq, PartialEq)]
enum Requested {
    Whole,
    Part(Range<u64>),
    Outside,
}

/// Reads `Range` for a file of `size` bytes. As HTTP allows, anything but a single well-formed
/// byte range is ignored.
fn parse_range(header: &str, size: u64) -> Requested {
    let Some((first, last)) = header
        .strip_prefix("bytes=")
        .and_then(|range| range.split_once('-'))
    else {
        return Requested::Whole;
    };
    let (start, end) = match (first.parse::<u64>(), last.parse::<u64>()) {
        (Ok(first), Ok(last)) if first <= last => (first, last.saturating_add(1).min(size)),
        (Ok(first), Err(_)) if last.is_empty() => (first, size),
        // `-n` is the last n bytes.
        (Err(_), Ok(count)) if first.is_empty() => (size.saturating_sub(count), size),
        _ => return Requested::Whole,
    };
    if start < end {
        Requested::Part(start..end)
    } else {
        Requested::Outside
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_single_ranges() {
        for (header, expected) in [
            ("bytes=0-3", Requested::Part(0..4)),
            ("bytes=4-", Requested::Part(4..10)),
            ("bytes=-3", Requested::Part(7..10)),
            ("bytes=-30", Requested::Part(0..10)),
            ("bytes=8-99", Requested::Part(8..10)),
            ("bytes=0-18446744073709551615", Requested::Part(0..10)),
            ("bytes=10-", Requested::Outside),
            ("bytes=-0", Requested::Outside),
            ("bytes=5-2", Requested::Whole),
            ("bytes=0-1,4-5", Requested::Whole),
            ("items=0-3", Requested::Whole),
            ("bytes=-", Requested::Whole),
        ] {
            assert_eq!(parse_range(header, 10), expected, "{header}");
        }
        assert_eq!(parse_range("bytes=0-", 0), Requested::Outside);
    }

    #[test]
    fn encodes_names_for_the_download_header() {
        assert_eq!(
            attachment("a \"b\"\r\nü.txt"),
            "attachment; filename*=UTF-8''a%20%22b%22%0D%0A%C3%BC.txt"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn gives_up_on_an_upload_that_sends_nothing() {
        let body = Body::from_stream(stream::pending::<io::Result<Vec<u8>>>());
        let error = incoming(body)
            .next()
            .await
            .expect("item")
            .expect_err("late");
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
    }
}
