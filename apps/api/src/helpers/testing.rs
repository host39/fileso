//! Helpers for colocated route tests: the real app on rsauth's in-memory fakes and shares in a
//! temporary folder, so no test needs Postgres.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};

use async_trait::async_trait;

use axum::Router;
use axum::body::Body;
use axum::extract::ConnectInfo;
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE, HOST};
use axum::http::{HeaderMap, Method, Request, StatusCode};
use fileso_core::{
    Device, DeviceRepository, DeviceService, DomainResult, Environment, FileService, LogLevel,
    Upload, UploadRepository, UploadService,
};
use fileso_database::{DbConfig, DbSsl};
use fileso_storage::{LocalStore, Shares};
use futures_util::{StreamExt, stream};
use http_body_util::BodyExt;
use rsauth::base64url::encode;
use rsauth::testing::{FakeOpaque, Fakes, SERVER};
use rsauth::{AuthConfig, RsAuth, Signups};
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;
use uuid::Uuid;

use crate::config::AppConfig;
use crate::{AppDependencies, create_app};

const SETUP_TOKEN: &str = "a-long-enough-setup-token";
const PASSWORD: &str = "correct horse battery";

/// The reverse proxy the test server trusts.
pub const PROXY: &str = "10.0.0.1";
/// A client on the network that the share `open` lists.
pub const NEIGHBOR: &str = "192.168.1.7";
/// A client anywhere else.
pub const STRANGER: &str = "203.0.113.9";

/// Local config whose database is unreachable (port 1), so readiness reports `down`.
pub fn config() -> AppConfig {
    AppConfig {
        environment: Environment::Local,
        server_name: "Attic".to_owned(),
        host: "127.0.0.1".to_owned(),
        port: 3000,
        log_level: LogLevel::Error,
        auto_migrate: false,
        cors_allowed_origins: Vec::new(),
        public_hosts: vec!["files.example.com".to_owned()],
        shares_file: None,
        web_dir: None,
        db: DbConfig {
            host: "127.0.0.1".to_owned(),
            port: 1,
            database: "test".to_owned(),
            username: "postgres".to_owned(),
            password: "postgres".to_owned(),
            ssl: DbSsl::Disabled,
            pool_max: 1,
            connection_timeout: Duration::from_millis(500),
        },
    }
}

/// The app on `config` without shares.
pub async fn app_with(config: AppConfig) -> Router {
    build(config, Shares::default()).await
}

pub async fn app() -> Router {
    app_with(config()).await
}

async fn build(config: AppConfig, shares: Shares) -> Router {
    let auth_config = AuthConfig::builder()
        .public_url(SERVER)
        .setup_token(SETUP_TOKEN)
        .opaque_setup(Fakes::SETUP)
        .registration(Signups::Open)
        .access_tokens(true)
        .trusted_proxies(vec![PROXY.parse().expect("address")])
        .build()
        .expect("valid auth config");
    let auth = RsAuth::builder()
        .ports(Fakes::new().ports())
        .config(auth_config)
        .build()
        .await
        .expect("rsauth on fakes");
    let store = Arc::new(LocalStore::new(shares.folders.clone()));
    let files = Arc::new(FileService::new(shares.shares.clone(), store.clone()));
    let uploads = UploadService::new(files.clone(), store, Arc::new(Uploads::default()));
    create_app(AppDependencies {
        db: fileso_database::create_pool(&config.db),
        config,
        auth,
        shares,
        files,
        uploads: Arc::new(uploads),
        devices: Arc::new(DeviceService::new(Arc::new(Devices::default()))),
    })
}

/// The app with three shares: `inbox` (read-write), `archive` (read-only), and `open`
/// (read-write, no sign-in from 192.168.1.0/24).
pub struct Server {
    pub app: Router,
    /// Holds a folder per share.
    pub disk: TempDir,
    /// The session of the administrator.
    pub owner: String,
}

impl Server {
    pub async fn start() -> Self {
        let disk = tempfile::tempdir().expect("folder");
        let mut file = String::new();
        for (name, settings) in [
            ("archive", ""),
            ("inbox", "access = \"read_write\""),
            (
                "open",
                "access = \"read_write\"\nnetworks = [\"192.168.1.0/24\"]",
            ),
        ] {
            let path = disk.path().join(name);
            std::fs::create_dir(&path).expect("share folder");
            file += &format!("[[share]]\nname = \"{name}\"\npath = {path:?}\n{settings}\n");
        }
        let app = build(config(), Shares::parse(&file).expect("valid shares")).await;
        let owner = register(&app, "owner").await;
        Self { app, disk, owner }
    }

    /// Sends a request with the administrator's session.
    pub async fn owner(&self, method: Method, uri: &str, body: impl Into<Body>) -> TestResponse {
        self.with(&self.owner, method, uri, body).await
    }

    /// Sends a request with a session or an access token.
    pub async fn with(
        &self,
        token: &str,
        method: Method,
        uri: &str,
        body: impl Into<Body>,
    ) -> TestResponse {
        send(self.app.clone(), request(method, uri, Some(token), body)).await
    }

    /// Sends `text`, signs the owner out, and only then ends the body. The answer must be `401`.
    pub async fn held(
        &self,
        method: &str,
        uri: &str,
        headers: &[(&'static str, &str)],
        text: &str,
    ) {
        let (app, owner) = (self.app.clone(), self.owner.clone());
        let sign_out = async move {
            let logout = request(Method::POST, "/api/auth/logout", Some(&owner), "");
            assert_eq!(send(app, logout).await.status, StatusCode::NO_CONTENT);
            Ok::<_, std::io::Error>(String::new())
        };
        let first = std::future::ready(Ok(text.to_owned()));
        let body = stream::once(first).chain(stream::once(sign_out));
        let method = method.parse().expect("method");
        let mut request = request(method, uri, Some(&self.owner), Body::from_stream(body));
        for (name, value) in headers {
            let value = value.parse().expect("header");
            request.headers_mut().insert(*name, value);
        }
        let answer = send(self.app.clone(), request).await;
        assert_eq!(answer.status, StatusCode::UNAUTHORIZED, "{}", answer.text);
    }

    pub fn write(&self, path: &str, text: &str) {
        std::fs::write(self.disk.path().join(path), text).expect("written");
    }

    pub fn text(&self, path: &str) -> String {
        std::fs::read_to_string(self.disk.path().join(path)).expect("readable")
    }
}

pub fn request(
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: impl Into<Body>,
) -> Request<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(CONTENT_TYPE, "application/json");
    if let Some(token) = token {
        builder = builder.header(AUTHORIZATION, format!("Bearer {token}"));
    }
    builder.body(body.into()).expect("request")
}

/// A request without sign-in from `peer`, addressed to `host`.
pub fn anonymous(method: Method, uri: &str, peer: &str, host: &str) -> Request<Body> {
    let mut request = request(method, uri, None, Body::empty());
    let peer = SocketAddr::new(peer.parse().expect("address"), 50_000);
    request.extensions_mut().insert(ConnectInfo(peer));
    request
        .headers_mut()
        .insert(HOST, host.parse().expect("host"));
    request
}

/// Registers an account and returns its session. The first one becomes the administrator.
pub async fn register(app: &Router, username: &str) -> String {
    let post = |uri: &str, body: Value| {
        send(
            app.clone(),
            request(Method::POST, uri, None, body.to_string()),
        )
    };
    let start = post(
        "/api/auth/opaque/register/start",
        json!({
            "username": username,
            "registrationRequest": encode(&FakeOpaque::request()),
        }),
    )
    .await;
    assert_eq!(start.status, StatusCode::OK, "{}", start.body);
    let finish = post(
        "/api/auth/opaque/register/finish",
        json!({
            "registration": start.body["data"]["registration"],
            "displayName": username,
            "setupToken": SETUP_TOKEN,
            "registrationRecord": encode(&FakeOpaque::upload(PASSWORD)),
        }),
    )
    .await;
    assert_eq!(finish.status, StatusCode::CREATED, "{}", finish.body);
    finish.body["data"]["token"]
        .as_str()
        .expect("a session")
        .to_owned()
}

pub struct TestResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    /// `null` when the body is not JSON.
    pub body: Value,
    pub text: String,
}

pub async fn send(app: Router, request: Request<Body>) -> TestResponse {
    let response = app.oneshot(request).await.expect("infallible router");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    TestResponse {
        status,
        headers,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        text: String::from_utf8_lossy(&bytes).into_owned(),
    }
}

pub async fn get(app: Router, uri: &str) -> TestResponse {
    let request = Request::builder()
        .uri(uri)
        .body(Body::empty())
        .expect("request");
    send(app, request).await
}

/// Uploads in memory, oldest first.
#[derive(Default)]
struct Uploads(Mutex<Vec<Upload>>);

impl Uploads {
    fn all(&self) -> MutexGuard<'_, Vec<Upload>> {
        self.0.lock().expect("no panic while locked")
    }
}

#[async_trait]
impl UploadRepository for Uploads {
    async fn create(&self, upload: &Upload) -> DomainResult<()> {
        self.all().push(upload.clone());
        Ok(())
    }

    async fn find(&self, id: Uuid) -> DomainResult<Option<Upload>> {
        Ok(self.all().iter().find(|upload| upload.id() == id).cloned())
    }

    async fn list(&self) -> DomainResult<Vec<Upload>> {
        Ok(self.all().iter().rev().cloned().collect())
    }

    async fn list_expired(&self, now: SystemTime) -> DomainResult<Vec<Upload>> {
        let mut uploads = self.all().clone();
        uploads.retain(|upload| upload.expires_at <= now);
        Ok(uploads)
    }

    async fn update(&self, changed: &Upload) -> DomainResult<()> {
        for upload in self.all().iter_mut() {
            if upload.id() == changed.id() {
                upload.clone_from(changed);
            }
        }
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        self.all().retain(|upload| upload.id() != id);
        Ok(())
    }
}

/// Devices in memory with their key digests, oldest first.
#[derive(Default)]
struct Devices(Mutex<Vec<(Device, [u8; 32])>>);

impl Devices {
    fn all(&self) -> MutexGuard<'_, Vec<(Device, [u8; 32])>> {
        self.0.lock().expect("no panic while locked")
    }
}

#[async_trait]
impl DeviceRepository for Devices {
    async fn create(&self, device: &Device, key_digest: [u8; 32]) -> DomainResult<()> {
        self.all().push((device.clone(), key_digest));
        Ok(())
    }

    async fn find_by_key(&self, key_digest: [u8; 32]) -> DomainResult<Option<Device>> {
        let all = self.all();
        let found = all.iter().find(|(_, digest)| *digest == key_digest);
        Ok(found.map(|(device, _)| device.clone()))
    }

    async fn list(&self) -> DomainResult<Vec<Device>> {
        Ok(self
            .all()
            .iter()
            .map(|(device, _)| device.clone())
            .collect())
    }

    async fn mark_seen(&self, id: Uuid, now: SystemTime) -> DomainResult<bool> {
        let mut all = self.all();
        let device = all.iter_mut().find(|(device, _)| device.id == id);
        Ok(device
            .map(|(device, _)| device.seen_at = Some(now))
            .is_some())
    }

    async fn delete(&self, id: Uuid) -> DomainResult<bool> {
        let mut all = self.all();
        let before = all.len();
        all.retain(|(device, _)| device.id != id);
        Ok(all.len() < before)
    }
}
