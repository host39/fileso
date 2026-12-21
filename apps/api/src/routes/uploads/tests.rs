use std::time::Duration;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::http::{HeaderName, Method, Request, StatusCode};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use futures_util::stream;
use serde_json::json;

use crate::helpers::testing::{NEIGHBOR, Server, TestResponse, anonymous, request, send};

const LOCAL: &str = "192.168.1.2:3000";

fn metadata(pairs: &[(&str, &str)]) -> String {
    let pairs: Vec<_> = pairs
        .iter()
        .map(|(key, value)| format!("{key} {}", BASE64_STANDARD.encode(value)))
        .collect();
    pairs.join(",")
}

fn with(mut request: Request<Body>, headers: &[(&'static str, &str)]) -> Request<Body> {
    for (name, value) in headers {
        request.headers_mut().insert(
            HeaderName::from_static(name),
            value.parse().expect("header"),
        );
    }
    request
}

fn number(response: &TestResponse, name: &str) -> u64 {
    let value = response.headers[name].to_str().expect("text");
    value.parse().expect("number")
}

fn failed(response: &TestResponse, status: StatusCode, code: &str) {
    assert_eq!(response.status, status, "{}", response.text);
    assert_eq!(response.body["code"], code, "{}", response.text);
}

/// The owner's tus client.
struct Client<'a>(&'a Server);

impl Client<'_> {
    async fn send(
        &self,
        method: Method,
        uri: &str,
        headers: &[(&'static str, &str)],
        body: Body,
    ) -> TestResponse {
        let request = request(method, uri, Some(&self.0.owner), body);
        let request = with(request, &[("tus-resumable", "1.0.0")]);
        send(self.0.app.clone(), with(request, headers)).await
    }

    async fn create(&self, size: usize, pairs: &[(&str, &str)]) -> TestResponse {
        let headers = [
            ("upload-length", size.to_string()),
            ("upload-metadata", metadata(pairs)),
        ];
        let headers = headers
            .each_ref()
            .map(|(name, value)| (*name, value.as_str()));
        self.send(Method::POST, "/api/uploads", &headers, Body::empty())
            .await
    }

    /// Creates the upload of `path` in `inbox` and returns its address.
    async fn start(&self, size: usize, path: &str) -> String {
        let created = self
            .create(size, &[("share", "inbox"), ("path", path)])
            .await;
        assert_eq!(created.status, StatusCode::CREATED, "{}", created.text);
        let location = &created.headers["location"];
        location.to_str().expect("text").to_owned()
    }

    async fn append(&self, uri: &str, offset: u64, body: impl Into<Body>) -> TestResponse {
        append(&self.0.app, &self.0.owner, uri, offset, body.into()).await
    }

    async fn offset(&self, uri: &str) -> u64 {
        let answer = self.send(Method::HEAD, uri, &[], Body::empty()).await;
        assert_eq!(answer.status, StatusCode::OK);
        number(&answer, "upload-offset")
    }
}

async fn append(app: &Router, token: &str, uri: &str, offset: u64, body: Body) -> TestResponse {
    let request = with(
        request(Method::PATCH, uri, Some(token), body),
        &[
            ("tus-resumable", "1.0.0"),
            ("content-type", "application/offset+octet-stream"),
            ("upload-offset", &offset.to_string()),
        ],
    );
    send(app.clone(), request).await
}

fn breaking(text: &'static str) -> Body {
    Body::from_stream(stream::iter([
        Ok(text),
        Err(std::io::Error::other("connection lost")),
    ]))
}

fn count(server: &Server, folder: &str) -> usize {
    let folder = server.disk.path().join(folder);
    std::fs::read_dir(folder).expect("folder").count()
}

#[tokio::test]
async fn resumes_after_a_dropped_connection() {
    let server = Server::start().await;
    let client = Client(&server);
    let uri = client.start(10, "a.bin").await;

    let broken = client.append(&uri, 0, breaking("0123")).await;
    failed(&broken, StatusCode::BAD_REQUEST, "UPLOAD_INTERRUPTED");
    let shown = server
        .owner(Method::GET, "/api/shares/inbox/entries", "")
        .await;
    assert_eq!(shown.body["total"], 0);
    let status = server.owner(Method::GET, &uri, "").await;
    assert_eq!(status.body["data"]["status"], "receiving");
    assert_eq!(status.body["data"]["received"], 4);

    assert_eq!(client.offset(&uri).await, 4);
    let some = client.append(&uri, 4, "45").await;
    assert_eq!(some.status, StatusCode::NO_CONTENT, "{}", some.text);
    assert_eq!(number(&some, "upload-offset"), 6);
    let rest = client.append(&uri, 6, "6789").await;
    assert_eq!(rest.status, StatusCode::NO_CONTENT, "{}", rest.text);
    assert_eq!(server.text("inbox/a.bin"), "0123456789");
    assert_eq!(count(&server, "inbox"), 1);

    // A client that missed the answer still learns that the file is stored.
    assert_eq!(client.offset(&uri).await, 10);
    let status = server.owner(Method::GET, &uri, "").await;
    assert_eq!(status.body["data"]["status"], "finished");
}

#[tokio::test]
async fn drops_bytes_that_were_never_confirmed() {
    let server = Server::start().await;
    let client = Client(&server);
    let uri = client.start(6, "a").await;
    client.append(&uri, 0, "012").await;

    // What a crash can leave behind: more bytes than the last checkpoint, not all of them right.
    let id = uri.rsplit('/').next().expect("id");
    let part = server.disk.path().join(format!("inbox/.fileso-part-{id}"));
    std::fs::write(&part, "012??").expect("written");
    client.append(&uri, 3, "345").await;
    assert_eq!(server.text("inbox/a"), "012345");
}

#[tokio::test]
async fn says_so_when_the_received_bytes_are_gone() {
    let server = Server::start().await;
    let client = Client(&server);
    let uri = client.start(6, "a").await;
    client.append(&uri, 0, "012").await;
    let id = uri.rsplit('/').next().expect("id");
    let part = server.disk.path().join(format!("inbox/.fileso-part-{id}"));
    std::fs::write(&part, "0").expect("written");

    let head = client.send(Method::HEAD, &uri, &[], Body::empty()).await;
    assert_eq!(head.status, StatusCode::NOT_FOUND);
    let patch = client.append(&uri, 3, "345").await;
    failed(&patch, StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
}

#[tokio::test]
async fn a_returning_client_does_not_wait_for_its_dead_connection() {
    let server = Server::start().await;
    let client = Client(&server);
    let uri = client.start(6, "a").await;
    let (sender, receiver) = futures_channel();
    let dead = tokio::spawn({
        let (app, token, uri) = (server.app.clone(), server.owner.clone(), uri.clone());
        async move { append(&app, &token, &uri, 0, receiver).await }
    });
    sender
        .send(Bytes::from_static(b"012"))
        .await
        .expect("sending");
    // Until the bytes have reached the server.
    while sender.capacity() == 0 {
        tokio::task::yield_now().await;
    }

    let offset = tokio::time::timeout(Duration::from_secs(5), client.offset(&uri))
        .await
        .expect("no waiting");
    let dead = dead.await.expect("answered");
    failed(&dead, StatusCode::BAD_REQUEST, "UPLOAD_INTERRUPTED");
    let rest = &"012345"[usize::try_from(offset).expect("small")..];
    client.append(&uri, offset, rest).await;
    assert_eq!(server.text("inbox/a"), "012345");
}

/// A body that stays open while its sender lives.
fn futures_channel() -> (tokio::sync::mpsc::Sender<Bytes>, Body) {
    let (sender, receiver) = tokio::sync::mpsc::channel(1);
    let body = stream::unfold(receiver, |mut receiver| async {
        let bytes: Bytes = receiver.recv().await?;
        Some((std::io::Result::Ok(bytes), receiver))
    });
    (sender, Body::from_stream(body))
}

#[tokio::test]
async fn a_taken_name_blocks_until_someone_decides() {
    let server = Server::start().await;
    let client = Client(&server);
    let uri = client.start(3, "a").await;
    server.write("inbox/a", "older");
    let blocked = client.append(&uri, 0, "new").await;
    failed(&blocked, StatusCode::UNPROCESSABLE_ENTITY, "ENTRY_EXISTS");
    let head = client.send(Method::HEAD, &uri, &[], Body::empty()).await;
    assert_eq!(head.status, StatusCode::UNPROCESSABLE_ENTITY);
    let status = server.owner(Method::GET, "/api/uploads", "").await;
    assert_eq!(status.body["items"][0]["status"], "blocked");
    assert_eq!(status.body["items"][0]["problem"]["code"], "ENTRY_EXISTS");
    assert_eq!(server.text("inbox/a"), "older");

    let finish = format!("{uri}/finish");
    let again = json!({ "path": "a" }).to_string();
    let again = server.owner(Method::POST, &finish, again).await;
    failed(&again, StatusCode::UNPROCESSABLE_ENTITY, "ENTRY_EXISTS");
    let renamed = json!({ "path": "b" }).to_string();
    let renamed = server.owner(Method::POST, &finish, renamed).await;
    assert_eq!(
        renamed.body["data"]["status"], "finished",
        "{}",
        renamed.text
    );
    assert_eq!(server.text("inbox/b"), "new");
    assert_eq!(server.text("inbox/a"), "older");
    assert_eq!(count(&server, "inbox"), 2);
}

#[tokio::test]
async fn refuses_at_the_start_what_cannot_end_well() {
    let server = Server::start().await;
    server.write("inbox/a", "older");
    let client = Client(&server);
    let huge = usize::try_from(i64::MAX).expect("64 bits");
    for (size, pairs, status, code) in [
        (
            1,
            vec![("share", "inbox"), ("path", "a")],
            StatusCode::UNPROCESSABLE_ENTITY,
            "ENTRY_EXISTS",
        ),
        (
            1,
            vec![
                ("share", "inbox"),
                ("path", "a"),
                ("overwrite", "true"),
                ("revision", "old"),
            ],
            StatusCode::UNPROCESSABLE_ENTITY,
            "ENTRY_CHANGED",
        ),
        (
            huge,
            vec![("share", "inbox"), ("path", "b")],
            StatusCode::UNPROCESSABLE_ENTITY,
            "STORAGE_FULL",
        ),
        (
            1,
            vec![("share", "archive"), ("path", "b")],
            StatusCode::FORBIDDEN,
            "FORBIDDEN",
        ),
        (
            1,
            vec![("share", "inbox"), ("path", "missing/b")],
            StatusCode::NOT_FOUND,
            "ENTITY_NOT_FOUND",
        ),
        (
            1,
            vec![("path", "b")],
            StatusCode::BAD_REQUEST,
            "VALIDATION_ERROR",
        ),
    ] {
        failed(&client.create(size, &pairs).await, status, code);
    }
    let uploads = server.owner(Method::GET, "/api/uploads", "").await;
    assert_eq!(uploads.body["total"], 0);
}

#[tokio::test]
async fn follows_the_protocol() {
    let server = Server::start().await;
    let client = Client(&server);
    let uri = client.start(3, "a").await;

    let skipped = client.append(&uri, 1, "bc").await;
    failed(&skipped, StatusCode::CONFLICT, "UPLOAD_OFFSET_MISMATCH");
    let too_long = client.append(&uri, 0, "abcd").await;
    failed(&too_long, StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
    let version = [("tus-resumable", "0.2.2")];
    let version = client
        .send(Method::HEAD, &uri, &version, Body::empty())
        .await;
    assert_eq!(version.status, StatusCode::PRECONDITION_FAILED);
    let kind = [("upload-offset", "0")];
    let kind = client.send(Method::PATCH, &uri, &kind, "abc".into()).await;
    failed(
        &kind,
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
        "UNSUPPORTED_MEDIA_TYPE",
    );

    let head = client.send(Method::HEAD, &uri, &[], Body::empty()).await;
    assert_eq!(number(&head, "upload-length"), 3);
    assert_eq!(head.headers["tus-resumable"], "1.0.0");
    assert_eq!(head.headers["cache-control"], "no-store");
    let expires = head.headers["upload-expires"].to_str().expect("text");
    assert!(expires.ends_with(" GMT"), "{expires}");

    let deleted = client.send(Method::DELETE, &uri, &[], Body::empty()).await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    assert_eq!(count(&server, "inbox"), 0);
    let gone = client.append(&uri, 0, "abc").await;
    failed(&gone, StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
}

#[tokio::test]
async fn an_empty_file_is_stored_at_once() {
    let server = Server::start().await;
    let client = Client(&server);
    let uri = client.start(0, "empty").await;
    assert_eq!(server.text("inbox/empty"), "");
    let status = server.owner(Method::GET, &uri, "").await;
    assert_eq!(status.body["data"]["status"], "finished");
}

#[tokio::test]
async fn a_neighbor_sees_only_its_own_uploads() {
    let server = Server::start().await;
    let private = Client(&server).start(3, "a").await;
    let neighbor = |method, uri: &str, peer| {
        let request = anonymous(method, uri, peer, LOCAL);
        with(
            request,
            &[
                ("upload-length", "3"),
                (
                    "upload-metadata",
                    &metadata(&[("share", "open"), ("path", "b")]),
                ),
            ],
        )
    };
    let created = send(
        server.app.clone(),
        neighbor(Method::POST, "/api/uploads", NEIGHBOR),
    )
    .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text);
    let own = created.headers["location"].to_str().expect("text");

    for (peer, uri, status) in [
        (NEIGHBOR, own, StatusCode::OK),
        ("192.168.1.8", own, StatusCode::NOT_FOUND),
        (NEIGHBOR, private.as_str(), StatusCode::NOT_FOUND),
    ] {
        let answer = send(server.app.clone(), neighbor(Method::GET, uri, peer)).await;
        assert_eq!(answer.status, status, "{peer} {uri}");
    }
    let listed = send(
        server.app.clone(),
        neighbor(Method::GET, "/api/uploads", NEIGHBOR),
    )
    .await;
    assert_eq!(listed.body["total"], 1);
    let all = server.owner(Method::GET, "/api/uploads", "").await;
    assert_eq!(all.body["total"], 2);
}
