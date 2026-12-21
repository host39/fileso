//! The web app (`WEB_DIR`): what no other route answers gets the file at its path, or
//! `index.html`, so the addresses of the app survive a reload.

use std::path::Path;

use axum::body::Body;
use axum::extract::Request;
use axum::http::header::{CACHE_CONTROL, CONTENT_SECURITY_POLICY};
use axum::http::{HeaderValue, Method};
use axum::response::{IntoResponse, Response};
use fileso_core::DomainError;
use fileso_middleware::{HttpError, not_found};
use tower_http::services::{ServeDir, ServeFile};

/// Only what the server itself sends may run or load. The password protocol is WebAssembly.
const POLICY: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; \
style-src 'self' 'unsafe-inline'; img-src 'self' data:; object-src 'none'; base-uri 'none'; \
form-action 'none'; frame-ancestors 'none'";

/// For files whose names change with their content.
const IMMUTABLE: &str = "public, max-age=31536000, immutable";

/// The files of the bundle in `folder`. `scripts/compress-web.mjs` writes the `.br` and `.gz`
/// copies that this sends to browsers that accept them.
pub fn files(folder: &Path) -> ServeDir<ServeFile> {
    let index = ServeFile::new(folder.join("index.html"))
        .precompressed_br()
        .precompressed_gzip();
    ServeDir::new(folder)
        .precompressed_br()
        .precompressed_gzip()
        .fallback(index)
}

pub async fn serve(mut files: ServeDir<ServeFile>, request: Request) -> Response {
    let path = request.uri().path();
    let is_api = ["/api", "/dav", "/health"].iter().any(|prefix| {
        path.strip_prefix(prefix)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    });
    if is_api || !matches!(*request.method(), Method::GET | Method::HEAD) {
        return not_found().await;
    }
    let is_static = path.starts_with("/static/");
    let response = match files.try_call(request).await {
        Ok(response) => response,
        Err(error) => {
            return HttpError::from(DomainError::internal("api.web.read.failed", error))
                .into_response();
        }
    };
    let mut response = response.map(Body::new);
    let is_page = response
        .headers()
        .get("content-type")
        .is_some_and(|kind| kind.as_bytes().starts_with(b"text/html"));
    if is_static && is_page {
        // The app was updated and this file is gone. The page in its place would not run.
        return not_found().await;
    }
    let cache = if is_static { IMMUTABLE } else { "no-cache" };
    let headers = response.headers_mut();
    headers.insert(CONTENT_SECURITY_POLICY, HeaderValue::from_static(POLICY));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static(cache));
    response
}

#[cfg(test)]
mod tests {
    use std::fs;

    use axum::Router;
    use axum::http::StatusCode;
    use tempfile::TempDir;

    use super::*;
    use crate::helpers::testing::{app, app_with, config, get, request, send};

    async fn app_with_bundle() -> (Router, TempDir) {
        let folder = tempfile::tempdir().expect("folder");
        fs::create_dir(folder.path().join("static")).expect("folder");
        fs::write(folder.path().join("index.html"), "<title>Fileso</title>").expect("page");
        fs::write(folder.path().join("static/app.js"), "run()").expect("script");
        fs::write(folder.path().join("static/app.js.br"), "small").expect("compressed");
        let mut config = config();
        config.web_dir = Some(folder.path().to_owned());
        (app_with(config).await, folder)
    }

    #[tokio::test]
    async fn every_address_of_the_app_gets_the_page() {
        let (app, _folder) = app_with_bundle().await;
        for uri in ["/", "/files/media/a%20b", "/healthy"] {
            let page = get(app.clone(), uri).await;
            assert_eq!(page.status, StatusCode::OK, "{uri}");
            assert_eq!(page.text, "<title>Fileso</title>", "{uri}");
            assert_eq!(page.headers[CONTENT_SECURITY_POLICY], POLICY);
            assert_eq!(page.headers[CACHE_CONTROL], "no-cache");
        }
    }

    #[tokio::test]
    async fn sends_files_compressed_when_the_browser_accepts_it() {
        let (app, _folder) = app_with_bundle().await;
        let plain = get(app.clone(), "/static/app.js").await;
        assert_eq!(plain.text, "run()");
        assert_eq!(plain.headers[CACHE_CONTROL], IMMUTABLE);

        let mut accepting = request(Method::GET, "/static/app.js", None, "");
        let br = HeaderValue::from_static("br");
        accepting.headers_mut().insert("accept-encoding", br);
        let compressed = send(app.clone(), accepting).await;
        assert_eq!(compressed.text, "small");
        assert_eq!(compressed.headers["content-encoding"], "br");

        let gone = get(app, "/static/old.js").await;
        assert_eq!(gone.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn other_requests_keep_their_json_errors() {
        let (app, _folder) = app_with_bundle().await;
        for (method, uri) in [
            (Method::GET, "/api"),
            (Method::GET, "/api/unknown"),
            (Method::GET, "/health/unknown"),
            (Method::POST, "/files"),
        ] {
            let answer = send(app.clone(), request(method, uri, None, "")).await;
            assert_eq!(answer.status, StatusCode::NOT_FOUND, "{uri}");
            assert_eq!(answer.body["code"], "NOT_FOUND", "{uri}");
        }
    }

    #[tokio::test]
    async fn without_a_bundle_there_is_no_page() {
        let answer = get(app().await, "/").await;
        assert_eq!(answer.status, StatusCode::NOT_FOUND);
    }
}
