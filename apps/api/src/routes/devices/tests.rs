//! The real server and a real device on the loopback network.

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{HeaderName, Method, StatusCode};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use fileso_core::{DeviceKey, FileService, UploadService};
use fileso_storage::{LocalStore, Shares, UploadFiles};
use fileso_tunnel::agent::{Agent, Server as ServerAddress};
use rustls::{ClientConfig, RootCertStore};
use serde_json::json;
use tempfile::TempDir;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use crate::helpers::serve::{Limits, serve};
use crate::helpers::testing::{NEIGHBOR, Server, TestResponse, anonymous, request, send};

struct Device {
    id: String,
    key: String,
    /// Holds the shared folders `inbox` (read-write) and `archive` (read-only), and the folder
    /// `private` that is not shared.
    disk: TempDir,
    running: Option<JoinHandle<()>>,
}

impl Drop for Device {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Device {
    async fn register(server: &Server, name: &str) -> Self {
        let body = json!({ "name": name, "kind": "laptop" }).to_string();
        let answer = server.owner(Method::POST, "/api/devices", body).await;
        assert_eq!(answer.status, StatusCode::CREATED, "{}", answer.text);
        let data = &answer.body["data"];
        let disk = tempfile::tempdir().expect("folder");
        for folder in ["inbox", "archive", "private", "state"] {
            std::fs::create_dir(disk.path().join(folder)).expect("folder");
            std::fs::write(disk.path().join(folder).join("a.txt"), folder).expect("written");
        }
        Self {
            id: data["device"]["id"].as_str().expect("id").to_owned(),
            key: data["key"].as_str().expect("key").to_owned(),
            disk,
            running: None,
        }
    }

    /// Runs the device program against a server at `address`.
    fn start(&mut self, address: &str) {
        let share = |name: &str, access: &str| {
            let path = self.disk.path().join(name);
            format!("[[share]]\nname = \"{name}\"\npath = {path:?}\naccess = \"{access}\"\n")
        };
        let file = share("inbox", "read_write") + &share("archive", "read_only");
        let shares = Shares::parse(&file).expect("valid shares");
        let store = Arc::new(LocalStore::new(shares.folders));
        let files = Arc::new(FileService::new(shares.shares, store.clone()));
        let state = Arc::new(UploadFiles::new(self.disk.path().join("state")));
        let agent = Agent {
            server: ServerAddress::parse(address).expect("address"),
            key: DeviceKey::parse(&self.key).expect("key"),
            tls: Arc::new(tls()),
            files: files.clone(),
            uploads: Arc::new(UploadService::new(files, store, state)),
        };
        self.running = Some(tokio::spawn(async move { agent.run().await }));
    }

    fn stop(&mut self) {
        if let Some(running) = self.running.take() {
            running.abort();
        }
    }

    fn uri(&self, rest: &str) -> String {
        format!("/api/devices/{}{rest}", self.id)
    }

    async fn is_online(&self, server: &Server) -> bool {
        let list = server.owner(Method::GET, "/api/devices", "").await;
        let devices = list.body["items"].as_array().expect("items");
        let device = devices.iter().find(|device| device["id"] == *self.id);
        device.is_some_and(|device| device["online"] == true)
    }

    async fn wait_until(&self, server: &Server, online: bool) {
        for _ in 0..500 {
            if self.is_online(server).await == online {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("the device never became online = {online}");
    }
}

/// Trusts nobody. The tests connect without TLS.
fn tls() -> ClientConfig {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("versions")
        .with_root_certificates(RootCertStore::empty())
        .with_no_client_auth()
}

async fn listen(server: &Server) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let address = listener.local_addr().expect("address");
    let app = server.app.clone();
    tokio::spawn(serve(
        listener,
        app,
        Limits::default(),
        std::future::pending(),
    ));
    format!("http://{address}")
}

async fn online() -> (Server, Device) {
    let server = Server::start().await;
    let mut device = Device::register(&server, "Laptop").await;
    device.start(&listen(&server).await);
    device.wait_until(&server, true).await;
    (server, device)
}

fn failed(response: &TestResponse, status: StatusCode, code: &str) {
    assert_eq!(response.status, status, "{}", response.text);
    assert_eq!(response.body["code"], code, "{}", response.text);
}

#[tokio::test]
async fn shares_only_the_chosen_folders() {
    let (server, device) = online().await;
    let shares = server.owner(Method::GET, &device.uri("/shares"), "").await;
    assert_eq!(
        shares.body["items"],
        json!([
            { "name": "archive", "access": "read_only" },
            { "name": "inbox", "access": "read_write" },
        ])
    );
    let file = |share: &str| device.uri(&format!("/shares/{share}/content?path=a.txt"));
    let read = server.owner(Method::GET, &file("archive"), "").await;
    assert_eq!(
        (read.status, read.text.as_str()),
        (StatusCode::OK, "archive")
    );
    let wanted = json!({ "device": device.id, "share": "archive", "path": "a.txt" }).to_string();
    let link = server.owner(Method::POST, "/api/downloads", wanted).await;
    let link = link.body["data"]["url"].as_str().expect("url").to_owned();
    let followed = send(
        server.app.clone(),
        request(Method::GET, &link, None, Body::empty()),
    )
    .await;
    assert_eq!(followed.text, "archive");
    for share in ["private", "state"] {
        let hidden = server.owner(Method::GET, &file(share), "").await;
        failed(&hidden, StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
    }
    let outside = device.uri("/shares/inbox/content?path=../private/a.txt");
    let outside = server.owner(Method::GET, &outside, "").await;
    failed(&outside, StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
}

#[tokio::test]
async fn the_device_refuses_writes_to_a_read_only_share() {
    let (server, device) = online().await;
    let new = |share: &str| device.uri(&format!("/shares/{share}/content?path=b.txt"));
    let stored = server.owner(Method::PUT, &new("inbox"), "hello").await;
    assert_eq!(stored.status, StatusCode::OK, "{}", stored.text);
    let written = std::fs::read_to_string(device.disk.path().join("inbox/b.txt"));
    assert_eq!(written.expect("stored"), "hello");
    let copy = json!({
        "source": { "share": "archive", "path": "a.txt" },
        "target": { "share": "inbox", "path": "c.txt" },
        "overwrite": false,
    });
    let copied = server
        .owner(Method::POST, &device.uri("/entries/copy"), copy.to_string())
        .await;
    assert_eq!(copied.status, StatusCode::OK, "{}", copied.text);
    assert!(device.disk.path().join("inbox/c.txt").exists());

    let refused = server.owner(Method::PUT, &new("archive"), "hello").await;
    failed(&refused, StatusCode::FORBIDDEN, "FORBIDDEN");
    assert!(!device.disk.path().join("archive/b.txt").exists());
}

#[tokio::test]
async fn only_the_owner_reaches_a_device() {
    let (server, device) = online().await;
    for uri in ["/api/devices".to_owned(), device.uri("/shares")] {
        let neighbor = anonymous(Method::GET, &uri, NEIGHBOR, "192.168.1.2:3000");
        let refused = send(server.app.clone(), neighbor).await;
        failed(&refused, StatusCode::FORBIDDEN, "FORBIDDEN");
        let device_key = request(Method::GET, &uri, Some(&device.key), Body::empty());
        let refused = send(server.app.clone(), device_key).await;
        assert_eq!(refused.status, StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn resumes_an_upload_after_the_device_was_gone() {
    let (server, mut device) = online().await;
    let header = |request: &mut axum::http::Request<Body>, name: &'static str, value: &str| {
        let value = value.parse().expect("header");
        let name = HeaderName::from_static(name);
        request.headers_mut().insert(name, value);
    };
    let encode = |text: &str| BASE64_STANDARD.encode(text);
    let uri = device.uri("/uploads");
    let mut create = request(Method::POST, &uri, Some(&server.owner), "");
    let metadata = format!("share {},path {}", encode("inbox"), encode("big.txt"));
    header(&mut create, "upload-metadata", &metadata);
    header(&mut create, "upload-length", "10");
    let created = send(server.app.clone(), create).await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text);
    let location = created.headers["location"]
        .to_str()
        .expect("text")
        .to_owned();
    assert!(location.starts_with(&uri), "{location}");

    let part = |offset: &str, body: &'static str| {
        let mut part = request(Method::PATCH, &location, Some(&server.owner), body);
        header(&mut part, "content-type", "application/offset+octet-stream");
        header(&mut part, "upload-offset", offset);
        send(server.app.clone(), part)
    };
    assert_eq!(part("0", "hello").await.status, StatusCode::NO_CONTENT);

    device.stop();
    device.wait_until(&server, false).await;
    failed(
        &part("5", "world").await,
        StatusCode::SERVICE_UNAVAILABLE,
        "DEVICE_OFFLINE",
    );

    device.start(&listen(&server).await);
    device.wait_until(&server, true).await;
    let known = server.owner(Method::HEAD, &location, "").await;
    assert_eq!(known.headers["upload-offset"], "5");
    assert_eq!(part("5", "world").await.status, StatusCode::NO_CONTENT);
    let stored = std::fs::read_to_string(device.disk.path().join("inbox/big.txt"));
    assert_eq!(stored.expect("stored"), "helloworld");
}

#[tokio::test]
async fn a_removed_device_is_disconnected_and_cannot_return() {
    let (server, device) = online().await;
    let removed = server.owner(Method::DELETE, &device.uri(""), "").await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    let gone = server.owner(Method::GET, &device.uri("/shares"), "").await;
    failed(&gone, StatusCode::SERVICE_UNAVAILABLE, "DEVICE_OFFLINE");

    let connect = |key: &str| {
        let request = request(Method::GET, "/api/devices/connect", Some(key), "");
        send(server.app.clone(), request)
    };
    let refused = connect(&device.key).await;
    failed(&refused, StatusCode::UNAUTHORIZED, "UNAUTHORIZED");
    let session = connect(&server.owner).await;
    failed(&session, StatusCode::UNAUTHORIZED, "UNAUTHORIZED");
    let again = server.owner(Method::DELETE, &device.uri(""), "").await;
    assert_eq!(again.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn file_managers_reach_a_device_too() {
    let (server, device) = online().await;
    let credentials = BASE64_STANDARD.encode(format!("me:{}", server.owner));
    let list = |authorization: Option<&str>| {
        let method = "PROPFIND".parse().expect("method");
        let mut list = request(method, &device.uri("/dav/inbox/"), None, "");
        list.headers_mut()
            .insert("depth", "1".parse().expect("header"));
        if let Some(value) = authorization {
            let value = value.parse().expect("header");
            list.headers_mut().insert("authorization", value);
        }
        send(server.app.clone(), list)
    };
    let asked = list(None).await;
    assert_eq!(asked.status, StatusCode::UNAUTHORIZED);
    assert!(asked.headers.contains_key("www-authenticate"));
    let listed = list(Some(&format!("Basic {credentials}"))).await;
    assert_eq!(listed.status, StatusCode::MULTI_STATUS, "{}", listed.text);
    assert!(
        listed.text.contains(&device.uri("/dav/inbox/a.txt")),
        "{}",
        listed.text
    );
}

#[tokio::test]
async fn a_held_upload_stores_nothing_on_a_device_after_signing_out() {
    let (server, device) = online().await;
    let uri = device.uri("/shares/inbox/content?path=late.txt");
    server.held("PUT", &uri, &[], "late").await;
    // The device hears of the broken upload on its own time.
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!device.disk.path().join("inbox/late.txt").exists());
}
