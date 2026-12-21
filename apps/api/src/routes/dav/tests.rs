use axum::body::Body;
use axum::http::{HeaderName, Method, Request, StatusCode};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;

use crate::helpers::testing::{NEIGHBOR, STRANGER, Server, TestResponse, anonymous, request, send};

fn method(name: &str) -> Method {
    name.parse().expect("method")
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

/// What a file manager sends for the owner: a name and a password.
async fn dav(
    server: &Server,
    name: &str,
    uri: &str,
    headers: &[(&'static str, &str)],
    body: &'static str,
) -> TestResponse {
    let credentials = BASE64_STANDARD.encode(format!("me:{}", server.owner));
    let request = with(
        request(method(name), uri, None, body),
        &[("authorization", &format!("Basic {credentials}"))],
    );
    send(server.app.clone(), with(request, headers)).await
}

#[tokio::test]
async fn asks_for_a_password() {
    let server = Server::start().await;
    let request = request(method("PROPFIND"), "/dav/", None, Body::empty());
    let response = send(server.app.clone(), request).await;
    assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    let challenge = response.headers["www-authenticate"].to_str().expect("text");
    assert!(challenge.starts_with("Basic "), "{challenge}");

    let api = send(
        server.app.clone(),
        crate::helpers::testing::request(Method::GET, "/api/shares", None, Body::empty()),
    )
    .await;
    // A browser would show its own password dialog over the web app.
    assert_eq!(api.headers["www-authenticate"], "Bearer");
}

#[tokio::test]
async fn says_what_it_can_do() {
    let server = Server::start().await;
    let options = dav(&server, "OPTIONS", "/dav/inbox/", &[], "").await;
    assert_eq!(options.status, StatusCode::OK);
    assert_eq!(options.headers["dav"], "1");
}

#[tokio::test]
async fn lists_shares_and_folders() {
    let server = Server::start().await;
    server.write("inbox/ä b.txt", "hello");
    let depth = [("depth", "1")];
    let shares = dav(&server, "PROPFIND", "/dav/", &depth, "").await;
    assert_eq!(shares.status, StatusCode::MULTI_STATUS);
    for share in ["/dav/archive/", "/dav/inbox/", "/dav/open/"] {
        assert!(shares.text.contains(share), "{}", shares.text);
    }
    let folder = dav(&server, "PROPFIND", "/dav/inbox", &depth, "").await;
    assert!(
        folder.text.contains("/dav/inbox/%C3%A4%20b.txt"),
        "{}",
        folder.text
    );
    assert!(folder.text.contains(">5</D:getcontentlength>"));
}

#[tokio::test]
async fn stores_reads_and_organizes_files() {
    let server = Server::start().await;
    let created = dav(&server, "PUT", "/dav/inbox/a.txt", &[], "one").await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text);
    let replaced = dav(&server, "PUT", "/dav/inbox/a.txt", &[], "two").await;
    assert_eq!(replaced.status, StatusCode::NO_CONTENT);
    let kept = [("if-none-match", "*")];
    let kept = dav(&server, "PUT", "/dav/inbox/a.txt", &kept, "three").await;
    assert_eq!(kept.status, StatusCode::PRECONDITION_FAILED);
    let part = [("range", "bytes=1-")];
    let part = dav(&server, "GET", "/dav/inbox/a.txt", &part, "").await;
    assert_eq!(part.text, "wo");

    let folder = dav(&server, "MKCOL", "/dav/inbox/new", &[], "").await;
    assert_eq!(folder.status, StatusCode::CREATED);
    let target = [("destination", "http://any.host/dav/open/b.txt")];
    let copied = dav(&server, "COPY", "/dav/inbox/a.txt", &target, "").await;
    assert_eq!(copied.status, StatusCode::CREATED, "{}", copied.text);
    assert_eq!(server.text("open/b.txt"), "two");
    let target = [("destination", "/dav/inbox/new/c.txt")];
    let moved = dav(&server, "MOVE", "/dav/inbox/a.txt", &target, "").await;
    assert_eq!(moved.status, StatusCode::CREATED, "{}", moved.text);
    assert_eq!(server.text("inbox/new/c.txt"), "two");
    let deleted = dav(&server, "DELETE", "/dav/inbox/new", &[], "").await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    let gone = dav(&server, "GET", "/dav/inbox/new/c.txt", &[], "").await;
    assert_eq!(gone.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_read_only_share_stays_as_it_is() {
    let server = Server::start().await;
    server.write("archive/a", "kept");
    let target = [("destination", "/dav/archive/b")];
    let away = [("destination", "/dav/inbox/b")];
    for (name, uri, headers) in [
        ("PUT", "/dav/archive/a", &[][..]),
        ("DELETE", "/dav/archive/a", &[]),
        ("DELETE", "/dav/archive", &[]),
        ("MKCOL", "/dav/archive/new", &[]),
        ("COPY", "/dav/archive/a", &target),
        ("MOVE", "/dav/archive/a", &away),
    ] {
        let refused = dav(&server, name, uri, headers, "").await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN, "{name} {uri}");
    }
    assert_eq!(server.text("archive/a"), "kept");
    let entries = std::fs::read_dir(server.disk.path().join("archive")).expect("folder");
    assert_eq!(entries.count(), 1);
}

#[tokio::test]
async fn never_deletes_the_source_to_make_room_for_its_copy() {
    let server = Server::start().await;
    dav(&server, "MKCOL", "/dav/inbox/a", &[], "").await;
    server.write("inbox/a/b", "kept");
    for name in ["COPY", "MOVE"] {
        for destination in ["/dav/inbox/a", "/dav/inbox/%61/", "/dav/inbox"] {
            let target = [("destination", destination)];
            let refused = dav(&server, name, "/dav/inbox/a/b", &target, "").await;
            assert_eq!(refused.status, StatusCode::FORBIDDEN, "{name}");
        }
    }
    assert_eq!(server.text("inbox/a/b"), "kept");
}

#[tokio::test]
async fn stays_inside_the_share() {
    let server = Server::start().await;
    server.write("inbox/a", "a");
    for uri in ["/dav/open/../inbox/a", "/dav/open/%2e%2e/inbox/a"] {
        let request = anonymous(Method::GET, uri, NEIGHBOR, "localhost");
        let refused = send(server.app.clone(), request).await;
        assert!(refused.status.is_client_error(), "{uri}");
    }
}

#[tokio::test]
async fn a_neighbor_sees_only_open_shares() {
    let server = Server::start().await;
    let ask = |uri, peer| {
        let request = anonymous(method("PROPFIND"), uri, peer, "192.168.1.2");
        send(server.app.clone(), with(request, &[("depth", "1")]))
    };
    let shares = ask("/dav/", NEIGHBOR).await;
    assert_eq!(shares.status, StatusCode::MULTI_STATUS);
    assert!(shares.text.contains("/dav/open/"));
    assert!(!shares.text.contains("inbox"));
    let hidden = ask("/dav/inbox/", NEIGHBOR).await;
    assert_eq!(hidden.status, StatusCode::UNAUTHORIZED);
    assert!(hidden.headers.contains_key("www-authenticate"));
    let stranger = ask("/dav/", STRANGER).await;
    assert_eq!(stranger.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn reads_a_refused_upload_to_its_end() {
    let server = Server::start().await;
    let (sender, receiver) = tokio::sync::mpsc::channel::<std::io::Result<&str>>(1);
    let body = Body::from_stream(futures_util::stream::unfold(
        receiver,
        |mut receiver| async { Some((receiver.recv().await?, receiver)) },
    ));
    let put = request(Method::PUT, "/dav/inbox/a", None, body);
    let answer = tokio::spawn(send(server.app.clone(), put));
    for _ in 0..10 {
        sender.send(Ok("more")).await.expect("still reading");
    }
    drop(sender);
    let answer = answer.await.expect("answered");
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}
