//! Which headers cross the tunnel. Everything else stays: a device must not see the owner's
//! session, and must not set cookies or loosen the security headers of the server's origin.

use axum::http::{HeaderMap, HeaderName, header};

const REQUEST: [HeaderName; 15] = [
    header::ACCEPT,
    header::CONTENT_LENGTH,
    header::CONTENT_TYPE,
    header::IF_MATCH,
    header::IF_NONE_MATCH,
    header::IF_RANGE,
    header::RANGE,
    HeaderName::from_static("depth"),
    HeaderName::from_static("destination"),
    HeaderName::from_static("overwrite"),
    HeaderName::from_static("tus-resumable"),
    HeaderName::from_static("upload-length"),
    HeaderName::from_static("upload-metadata"),
    HeaderName::from_static("upload-offset"),
    HeaderName::from_static("x-request-id"),
];
const RESPONSE: [HeaderName; 15] = [
    header::ACCEPT_RANGES,
    header::ALLOW,
    header::CACHE_CONTROL,
    header::CONTENT_DISPOSITION,
    header::CONTENT_LENGTH,
    header::CONTENT_RANGE,
    header::CONTENT_TYPE,
    header::ETAG,
    header::LAST_MODIFIED,
    header::LOCATION,
    HeaderName::from_static("dav"),
    HeaderName::from_static("tus-resumable"),
    HeaderName::from_static("upload-expires"),
    HeaderName::from_static("upload-length"),
    HeaderName::from_static("upload-offset"),
];

/// What a device gets to see of a request.
pub fn request_headers(headers: &HeaderMap) -> HeaderMap {
    only(headers, &REQUEST)
}

/// What a client gets to see of a device's answer.
pub fn response_headers(headers: &HeaderMap) -> HeaderMap {
    only(headers, &RESPONSE)
}

fn only(headers: &HeaderMap, names: &[HeaderName]) -> HeaderMap {
    names
        .iter()
        .filter_map(|name| Some((name.clone(), headers.get(name)?.clone())))
        .collect()
}
