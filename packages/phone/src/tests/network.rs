//! The phone with another Fileso on a real port.

use axum::extract::Request as Incoming;
use axum::middleware::{Next, from_fn};
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
use axum::{Extension, Json};
use fileso_core::Caller;
use fileso_middleware::FileCaller;
use fileso_routes::{dav, quick, transfers};
use tokio::net::TcpListener;

use super::*;

const TOKEN: &str = "token-of-the-owner";

struct Server {
    files: TempDir,
    router: Router,
    port: u16,
    running: JoinHandle<()>,
}

async fn only_the_owner(request: Incoming, next: Next) -> axum::response::Response {
    let sent = request.headers().get("authorization");
    let expected = format!("Bearer {TOKEN}");
    let known = sent.is_some_and(|value| value == expected.as_str());
    let path = request.uri().path();
    if known || path == "/health" || path.starts_with("/dav") {
        next.run(request).await
    } else {
        StatusCode::UNAUTHORIZED.into_response()
    }
}

async fn server() -> Server {
    let files = tempfile::tempdir().expect("files");
    let state = files.path().join("state");
    let root = files.path().join("docs");
    for folder in [&state, &root] {
        fs::create_dir_all(folder).expect("folder");
    }
    let name = ShareName::parse("docs").expect("share");
    let store = Arc::new(LocalStore::new(BTreeMap::from([(name.clone(), root)])));
    let share = Share {
        name,
        access: Access::ReadWrite,
        networks: Vec::new(),
    };
    let service = Arc::new(FileService::new(vec![share], store.clone()));
    let uploads = UploadService::new(service.clone(), store, Arc::new(UploadFiles::new(state)));
    let state = FilesState {
        files: service,
        uploads: Arc::new(uploads),
        api: "/api".into(),
        dav: "/dav".into(),
    };
    let (routes, _) = quick().merge(transfers()).split_for_parts();
    let registered = json!({ "data": {
        "device": { "id": "5f0c7a52-7a39-4a43-9a43-0f2f1c1d5a11", "name": "Phone", "kind": "phone", "online": false,
            "createdAt": "2026-01-01T00:00:00Z", "seenAt": null },
        "key": fileso_core::DeviceKey::generate().expect("key").reveal(),
    } });
    let router = Router::new()
        .route(
            "/health",
            get(async || Json(json!({ "status": "healthy" }))),
        )
        .route(
            "/api/devices",
            post(async || (StatusCode::CREATED, Json(registered))),
        )
        .route("/api/devices/{id}", delete(async || StatusCode::NO_CONTENT))
        .nest("/api", routes.with_state(state.clone()))
        .merge(dav::router(state))
        .layer(Extension(FileCaller(Caller::Owner)))
        .layer(from_fn(only_the_owner));
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("port");
    let port = listener.local_addr().expect("address").port();
    let mut server = Server {
        files,
        router,
        port,
        running: tokio::spawn(async {}),
    };
    server.listen(listener);
    server
}

impl Server {
    fn listen(&mut self, listener: TcpListener) {
        let router = self.router.clone();
        self.running = tokio::spawn(async move {
            axum::serve(listener, router).await.expect("served");
        });
    }

    fn file(&self, path: &str) -> PathBuf {
        self.files.path().join("docs").join(path)
    }
}

fn request(server: &Server, password: Option<&str>) -> Value {
    json!({
        "kind": "fileso", "name": "Home", "address": format!("http://127.0.0.1:{}", server.port),
        "port": null, "folder": "", "user": "", "password": password, "encrypted": false,
        "savesPassword": true, "fingerprint": null,
    })
}

impl Device {
    async fn add(&self, server: &Server) -> String {
        let (status, answer) = self
            .json("POST", "/connections", request(server, Some(TOKEN)))
            .await;
        assert_eq!(status, StatusCode::CREATED, "{answer}");
        answer["data"]["id"].as_str().expect("id").to_owned()
    }

    async fn start(&self, source: Value, target: Value, moves: bool) -> String {
        let body =
            json!({ "source": source, "target": target, "moves": moves, "overwrite": false });
        let (status, answer) = self.json("POST", "/transfers", body).await;
        assert_eq!(status, StatusCode::CREATED, "{answer}");
        answer["data"]["id"].as_str().expect("id").to_owned()
    }

    async fn wait(&self, id: &str, state: &str) -> Value {
        for _ in 0..200 {
            let transfers = self.get("/transfers").await;
            let mut items = transfers["items"].as_array().expect("items").iter();
            let found = items.find(|item| item["id"] == id).expect("transfer");
            if found["state"] == state {
                return found.clone();
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("never {state}: {}", self.get("/transfers").await);
    }

    async fn restart(self) -> Self {
        self.services.transfers.halt();
        boot(self.storage, self.files, self.state).await
    }
}

fn phone(path: &str) -> Value {
    json!({ "device": null, "share": "main", "path": path })
}

fn remote(device: &str, path: &str) -> Value {
    json!({ "device": device, "share": "docs", "path": path })
}

#[tokio::test]
async fn reaches_a_server_and_remembers_it() {
    let (device, server) = (device().await, server().await);
    fs::write(server.file("a b.txt"), "remote").expect("file");
    let id = device.add(&server).await;
    let saved = fs::read_to_string(device.state.path().join("connections.json")).expect("saved");
    assert!(!saved.contains(TOKEN));

    let device = device.restart().await;
    let list = device
        .get(&format!("/devices/{id}/shares/docs/entries"))
        .await;
    assert_eq!(list["items"][0]["name"], "a b.txt");
    let path = format!("/secret/api/devices/{id}/shares/docs/content?path=a%20b.txt");
    let request = Request::get(path).body(Body::empty()).expect("request");
    let body = device.send(request).await.into_body().collect().await;
    assert_eq!(body.expect("body").to_bytes().as_ref(), b"remote");

    let (status, _) = device
        .json("DELETE", &format!("/connections/{id}"), json!(null))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(device.get("/connections").await["total"], 0);
}

#[tokio::test]
async fn saves_nothing_that_does_not_work() {
    let (device, server) = (device().await, server().await);
    for (password, address, code) in [
        ("wrong", None, "REMOTE_SIGN_IN_FAILED"),
        (TOKEN, Some("http://127.0.0.1:1"), "REMOTE_UNREACHABLE"),
        (TOKEN, Some("127.0.0.1"), "VALIDATION_ERROR"),
        (TOKEN, Some("http://127.0.0.1/path"), "VALIDATION_ERROR"),
    ] {
        let mut request = request(&server, Some(password));
        if let Some(address) = address {
            request["address"] = json!(address);
        }
        let (_, answer) = device.json("POST", "/connections", request).await;
        assert_eq!(answer["code"], code, "{answer}");
    }
    assert_eq!(device.get("/connections").await["total"], 0);
}

#[tokio::test]
async fn waits_for_a_token_and_lets_someone_sign_in_until_then() {
    let (device, server) = (device().await, server().await);
    let (_, answer) = device
        .json("POST", "/connections", request(&server, None))
        .await;
    assert_eq!(answer["data"]["locked"], true);
    let id = answer["data"]["id"].as_str().expect("id");
    let shares = format!("/devices/{id}/shares");
    let (status, _) = device.json("GET", &shares, json!(null)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let password = json!({ "password": TOKEN });
    let (_, answer) = device
        .json("PUT", &format!("/connections/{id}/password"), password)
        .await;
    assert_eq!(answer["data"]["locked"], false);
    assert_eq!(device.get(&shares).await["total"], 1);
}

#[tokio::test]
async fn copies_and_moves_folders_both_ways() {
    let (device, server) = (device().await, server().await);
    let id = device.add(&server).await;
    let copied = device
        .start(phone("Download"), remote(&id, "Saved"), false)
        .await;
    let done = device.wait(&copied, "finished").await;
    assert_eq!(done["size"], done["sent"]);
    let read = |path: PathBuf| fs::read_to_string(path).expect("copied");
    assert_eq!(read(server.file("Saved/old.pdf")), "old document");

    let moved = device
        .start(remote(&id, "Saved"), phone("Back"), true)
        .await;
    device.wait(&moved, "finished").await;
    assert_eq!(read(device.files.path().join("Back/app.apk")), "installer");
    assert!(!server.file("Saved").exists());

    let inside = device.start(phone("Back"), phone("Music/Back"), true).await;
    device.wait(&inside, "finished").await;
    assert!(device.files.path().join("Music/Back/old.pdf").exists());
}

#[tokio::test]
async fn copies_to_a_server_that_takes_only_whole_files() {
    let (device, server) = (device().await, server().await);
    let mut request = request(&server, None);
    request["kind"] = json!("webdav");
    request["address"] = json!(format!("http://127.0.0.1:{}/dav/docs", server.port));
    let (status, answer) = device.json("POST", "/connections", request).await;
    assert_eq!(status, StatusCode::CREATED, "{answer}");
    let id = answer["data"]["id"].as_str().expect("id");
    let there = |path: &str| json!({ "device": id, "share": "files", "path": path });
    fs::write(device.files.path().join("Download/empty"), "").expect("file");
    let copied = device.start(phone("Download"), there("Saved"), false).await;
    device.wait(&copied, "finished").await;
    let read = |path: &str| fs::read_to_string(server.file(path)).expect("copied");
    assert_eq!(read("Saved/old.pdf"), "old document");
    assert_eq!(read("Saved/empty"), "");
    let taken = device
        .start(phone("Download/old.pdf"), there("Saved/old.pdf"), false)
        .await;
    device.wait(&taken, "taken").await;
    let moved = device.start(there("Saved"), there("Moved"), true).await;
    device.wait(&moved, "finished").await;
    assert_eq!(read("Moved/app.apk"), "installer");
}

#[tokio::test]
async fn asks_before_it_replaces() {
    let (device, server) = (device().await, server().await);
    let id = device.add(&server).await;
    for (name, content) in [("old.pdf", "theirs"), ("app.apk", "theirs")] {
        fs::write(server.file(name), content).expect("file");
    }
    for (name, overwrite) in [("old.pdf", false), ("app.apk", true)] {
        let source = phone(&format!("Download/{name}"));
        let transfer = device.start(source, remote(&id, name), false).await;
        device.wait(&transfer, "taken").await;
        let path = format!("/transfers/{transfer}/settle");
        device
            .json("POST", &path, json!({ "overwrite": overwrite }))
            .await;
        device.wait(&transfer, "finished").await;
    }
    let read = |name: &str| fs::read_to_string(server.file(name)).expect("file");
    assert_eq!(read("old.pdf"), "theirs");
    assert_eq!(read("old (2).pdf"), "old document");
    assert_eq!(read("app.apk"), "installer");
}

#[tokio::test(flavor = "multi_thread")]
async fn goes_on_after_the_connection_and_the_app_were_gone() {
    let (device, mut server) = (device().await, server().await);
    let id = device.add(&server).await;
    let content: Vec<u8> = (0..200_000_000_u32)
        .map(|index| (index >> 8) as u8)
        .collect();
    fs::write(device.files.path().join("film.mkv"), &content).expect("file");
    let transfer = device
        .start(phone("film.mkv"), remote(&id, "film.mkv"), false)
        .await;
    loop {
        let list = device.get("/transfers").await;
        if list["items"][0]["sent"].as_u64() > Some(80_000_000) {
            break;
        }
        assert_ne!(
            list["items"][0]["state"], "finished",
            "too fast to interrupt"
        );
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    server.running.abort();
    let paused = format!("/transfers/{transfer}/pause");
    device.json("POST", &paused, json!(null)).await;
    let device = device.restart().await;
    assert_eq!(device.wait(&transfer, "paused").await["state"], "paused");

    let resumed = format!("/transfers/{transfer}/resume");
    device.json("POST", &resumed, json!(null)).await;
    let waiting = device.wait(&transfer, "running").await;
    assert!(waiting["sent"].as_u64() > Some(0));
    let listener = TcpListener::bind(("127.0.0.1", server.port)).await;
    server.listen(listener.expect("the same port"));
    device.wait(&transfer, "finished").await;
    assert!(fs::read(server.file("film.mkv")).expect("file") == content);
}

#[tokio::test]
async fn cancels() {
    let (device, server) = (device().await, server().await);
    let id = device.add(&server).await;
    server.running.abort();
    let transfer = device
        .start(phone("Download/old.pdf"), remote(&id, "old.pdf"), false)
        .await;
    let path = format!("/transfers/{transfer}");
    device.json("DELETE", &path, json!(null)).await;
    assert_eq!(device.get("/transfers").await["total"], 0);
    let (_, answer) = device.json("DELETE", &path, json!(null)).await;
    assert_eq!(answer["code"], "ENTITY_NOT_FOUND");
}

#[tokio::test]
async fn shares_only_with_a_server() {
    let (device, server) = (device().await, server().await);
    let id = device.add(&server).await;
    let sharing = |enabled: bool, connection: Value| {
        json!({ "enabled": enabled, "connection": connection, "name": "Phone",
            "folders": [{ "share": "main", "path": "DCIM/Camera", "access": "read_only" }] })
    };
    let (_, answer) = device
        .json("PUT", "/sharing", sharing(true, json!(null)))
        .await;
    assert_eq!(answer["code"], "VALIDATION_ERROR");
    let (status, answer) = device
        .json("PUT", "/sharing", sharing(true, json!(id)))
        .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(
        answer["data"]["device"],
        "5f0c7a52-7a39-4a43-9a43-0f2f1c1d5a11"
    );
    let saved = fs::read_to_string(device.state.path().join("sharing.json")).expect("saved");
    assert!(!saved.contains("fsd_"), "{saved}");

    let device = device.restart().await;
    assert!(*device.services.sharing.active().borrow());
    let path = format!("/connections/{id}");
    device.json("DELETE", &path, json!(null)).await;
    let status = device.get("/sharing").await;
    assert_eq!(status["data"]["sharing"]["enabled"], false);
    assert!(!*device.services.sharing.active().borrow());
}

#[tokio::test]
async fn moves_a_folder_without_what_its_links_lead_to() {
    let (device, server) = (device().await, server().await);
    let id = device.add(&server).await;
    fs::create_dir_all(server.file("Trip/day")).expect("folder");
    fs::write(server.file("Trip/a.txt"), "a").expect("file");
    fs::write(server.file("Trip/day/b.txt"), "b").expect("file");
    std::os::unix::fs::symlink("day", server.file("Trip/link")).expect("link");

    let moved = device.start(remote(&id, "Trip"), phone("Trip"), true).await;
    let done = device.wait(&moved, "finished").await;
    assert!(done["message"].is_string(), "{done}");
    assert!(device.files.path().join("Trip/a.txt").exists());
    assert!(device.files.path().join("Trip/day/b.txt").exists());
    assert!(!device.files.path().join("Trip/link").exists());
    assert!(!server.file("Trip/a.txt").exists());
    assert!(server.file("Trip/link").is_symlink());
}

#[tokio::test]
async fn stops_sharing_when_the_connection_leads_to_another_server() {
    let (device, first, second) = (device().await, server().await, server().await);
    let id = device.add(&first).await;
    let sharing = json!({ "enabled": true, "connection": id, "name": "Phone",
        "folders": [{ "share": "main", "path": "Music", "access": "read_only" }] });
    device.json("PUT", "/sharing", sharing).await;
    let path = format!("/connections/{id}");

    let (status, _) = device
        .json("PUT", &path, request(&first, Some(TOKEN)))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(*device.services.sharing.active().borrow());

    let (status, _) = device
        .json("PUT", &path, request(&second, Some(TOKEN)))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!*device.services.sharing.active().borrow());
    let status = device.get("/sharing").await;
    assert_eq!(status["data"]["sharing"]["enabled"], false);
    assert_eq!(status["data"]["device"], json!(null));
}
