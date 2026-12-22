use std::fs;
use std::time::{Duration, SystemTime};

use axum::body::Body;
use axum::http::header::{ACCESS_CONTROL_ALLOW_ORIGIN, ORIGIN, RANGE};
use axum::http::{Request, Response, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

use super::*;

mod network;

const PAGE: &str = "http://tauri.localhost";

struct Device {
    router: Router,
    files: TempDir,
    state: TempDir,
    storage: Storage,
    services: Services,
}

/// Reverses the text, which is enough to see that it was sealed.
struct Backwards;

#[async_trait::async_trait]
impl Vault for Backwards {
    async fn seal(&self, secret: &str) -> DomainResult<String> {
        Ok(secret.chars().rev().collect())
    }

    async fn open(&self, sealed: &str) -> DomainResult<String> {
        self.seal(sealed).await
    }
}

async fn device() -> Device {
    let files = tempfile::tempdir().expect("files");
    let state = tempfile::tempdir().expect("state");
    for (path, content) in [
        ("DCIM/Camera/new.jpg", "new picture"),
        ("DCIM/Camera/.thumbnails/a.jpg", "hidden"),
        ("Download/old.pdf", "old document"),
        ("Download/app.apk", "installer"),
        ("Android/data/app/private.jpg", "private"),
    ] {
        let path = files.path().join(path);
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        fs::write(path, content).expect("file");
    }
    fs::create_dir_all(files.path().join("Music")).expect("folder");
    fs::create_dir_all(files.path().join("Documents/Empty")).expect("folder");
    let old = SystemTime::now() - Duration::from_secs(100 * 24 * 60 * 60);
    let document = fs::File::options()
        .write(true)
        .open(files.path().join("Download/old.pdf"))
        .expect("document");
    document.set_modified(old).expect("time");
    let storage = Storage {
        share: ShareName::parse("main").expect("share"),
        name: "Main Storage".to_owned(),
        path: files.path().to_owned(),
        removable: false,
    };
    boot(storage, files, state).await
}

async fn boot(storage: Storage, files: TempDir, state: TempDir) -> Device {
    let (folder, vault) = (state.path().to_owned(), Arc::new(Backwards));
    let (router, services) = assemble(
        std::slice::from_ref(&storage),
        folder,
        vault,
        "secret",
        PAGE,
    )
    .await;
    Device {
        router,
        files,
        state,
        storage,
        services,
    }
}

impl Device {
    async fn send(&self, request: Request<Body>) -> Response<Body> {
        self.router.clone().oneshot(request).await.expect("answer")
    }

    async fn json(&self, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
        let request = Request::builder()
            .method(method)
            .uri(format!("/secret/api{path}"))
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()));
        let response = self.send(request.expect("request")).await;
        let status = response.status();
        let body = response.into_body().collect().await.expect("body");
        let body = serde_json::from_slice(&body.to_bytes()).unwrap_or_default();
        (status, body)
    }

    async fn get(&self, path: &str) -> Value {
        let request = Request::get(format!("/secret/api{path}")).body(Body::empty());
        let response = self.send(request.expect("request")).await;
        assert_eq!(response.status(), StatusCode::OK, "{path}");
        let body = response.into_body().collect().await.expect("body");
        serde_json::from_slice(&body.to_bytes()).expect("JSON")
    }

    async fn names(&self, path: &str) -> Vec<String> {
        let list = self.get(path).await;
        let items = list["items"].as_array().expect("items").iter();
        items
            .map(|item| item["entry"]["path"].as_str().expect("path").to_owned())
            .collect()
    }
}

#[tokio::test]
async fn answers_only_below_the_secret() {
    let device = device().await;
    for path in ["/api/shares", "/wrong/api/shares", "/secret/api/nothing"] {
        let request = Request::get(path).body(Body::empty()).expect("request");
        assert_eq!(device.send(request).await.status(), StatusCode::NOT_FOUND);
    }
    let shares = device.get("/shares").await;
    assert_eq!(shares["items"][0]["access"], "read_write");
}

#[tokio::test]
async fn lets_only_the_page_of_the_app_read_answers() {
    let device = device().await;
    for (origin, allowed) in [(PAGE, Some(PAGE)), ("http://localhost", None)] {
        let request = Request::get("/secret/api/shares").header(ORIGIN, origin);
        let response = device
            .send(request.body(Body::empty()).expect("request"))
            .await;
        let header = response.headers().get(ACCESS_CONTROL_ALLOW_ORIGIN);
        assert_eq!(header.map(|value| value.to_str().expect("text")), allowed);
    }
}

#[tokio::test]
async fn plays_a_file_from_the_middle() {
    let request = Request::get("/secret/api/shares/main/content?path=DCIM%2FCamera%2Fnew.jpg")
        .header(RANGE, "bytes=4-")
        .body(Body::empty());
    let response = device().await.send(request.expect("request")).await;
    assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
    let body = response.into_body().collect().await.expect("body");
    assert_eq!(body.to_bytes().as_ref(), b"picture");
}

#[tokio::test]
async fn counts_what_is_on_the_phone() {
    let device = device().await;
    let summary = device.get("/library").await;
    let count = |group: &str| {
        let items = summary["items"].as_array().expect("items").iter();
        let found = items.filter(|item| item["group"] == group);
        found.map(|item| item["count"].clone()).collect::<Vec<_>>()
    };
    assert_eq!(count("images"), [json!(1)]);
    assert_eq!(count("documents"), [json!(1)]);
    assert_eq!(count("downloads"), [json!(2)]);
    assert_eq!(count("installers"), [json!(1)]);
    assert_eq!(count("large_files"), [json!(0)]);
    assert_eq!(count("old_downloads"), [json!(1)]);
    assert_eq!(count("empty_folders"), [json!(1)]);
}

#[tokio::test]
async fn lists_groups_and_searches() {
    let device = device().await;
    assert_eq!(
        device.names("/library/old_downloads").await,
        ["Download/old.pdf"]
    );
    assert_eq!(
        device.names("/library/empty_folders").await,
        ["Documents/Empty"]
    );
    assert_eq!(
        device.names("/library/all?text=NEW").await,
        ["DCIM/Camera/new.jpg"]
    );
    assert!(device.names("/library/all?text=private").await.is_empty());
    assert_eq!(device.names("/library/all?limit=1&offset=2").await.len(), 1);
}

#[tokio::test]
async fn leaves_out_what_was_deleted_since_the_scan() {
    let device = device().await;
    assert_eq!(device.names("/library/images").await.len(), 1);
    fs::remove_file(device.files.path().join("DCIM/Camera/new.jpg")).expect("deleted");
    assert!(device.names("/library/images").await.is_empty());
}

#[tokio::test]
async fn tells_how_full_a_storage_is() {
    let storages = device().await.get("/storages").await;
    let storage = &storages["items"][0];
    assert_eq!(storage["name"], "Main Storage");
    assert!(storage["size"].as_u64() >= storage["free"].as_u64());
}
