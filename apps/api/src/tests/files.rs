use axum::body::Body;
use axum::http::header::{
    CONTENT_DISPOSITION, CONTENT_RANGE, CONTENT_TYPE, ETAG, HeaderName, IF_MATCH, IF_NONE_MATCH,
    IF_RANGE, RANGE,
};
use axum::http::{Method, StatusCode};
use futures_util::stream;
use serde_json::{Value, json};

use crate::helpers::testing::{
    NEIGHBOR, PROXY, STRANGER, Server, TestResponse, anonymous, register, request, send,
};

const LOCAL: &str = "192.168.1.2:3000";

fn failed(response: &TestResponse, status: StatusCode, code: &str) {
    assert_eq!(response.status, status, "{}", response.text);
    assert_eq!(response.body["code"], code, "{}", response.text);
}

fn names(response: &TestResponse) -> Vec<&str> {
    response.body["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter_map(|item| item["name"].as_str())
        .collect()
}

async fn download(server: &Server, uri: &str, headers: &[(HeaderName, &str)]) -> TestResponse {
    let mut request = request(Method::GET, uri, Some(&server.owner), Body::empty());
    for (name, value) in headers {
        request
            .headers_mut()
            .insert(name, value.parse().expect("header"));
    }
    send(server.app.clone(), request).await
}

async fn access_token(server: &Server, scopes: &[&str]) -> String {
    let body = json!({ "name": "script", "scopes": scopes, "expiresInDays": 1 });
    let created = server
        .owner(Method::POST, "/api/auth/tokens", body.to_string())
        .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text);
    created.body["data"]["token"]
        .as_str()
        .expect("token")
        .to_owned()
}

#[tokio::test]
async fn uploads_browses_and_downloads() {
    let server = Server::start().await;
    let stored = server
        .owner(
            Method::PUT,
            "/api/shares/inbox/content?path=n%C3%B6te.txt",
            "hello",
        )
        .await;
    assert_eq!(stored.status, StatusCode::OK, "{}", stored.text);
    assert_eq!(stored.body["data"]["size"], 5);
    assert!(stored.body["data"]["modifiedAt"].is_string());

    let listed = server
        .owner(Method::GET, "/api/shares/inbox/entries", "")
        .await;
    assert_eq!(names(&listed), ["nöte.txt"]);
    assert_eq!(listed.body["items"][0], stored.body["data"]);

    let file = download(&server, "/api/shares/inbox/content?path=n%C3%B6te.txt", &[]).await;
    assert_eq!((file.status, file.text.as_str()), (StatusCode::OK, "hello"));
    assert_eq!(file.headers[CONTENT_TYPE], "text/plain");
    assert_eq!(
        file.headers[CONTENT_DISPOSITION],
        "attachment; filename*=UTF-8''n%C3%B6te.txt"
    );
}

#[tokio::test]
async fn resumes_a_download_only_while_the_file_is_the_same() {
    let server = Server::start().await;
    server.write("inbox/a", "0123456789");
    let uri = "/api/shares/inbox/content?path=a";
    let whole = download(&server, uri, &[]).await;
    let etag = whole.headers[ETAG].to_str().expect("etag").to_owned();

    let rest = download(&server, uri, &[(RANGE, "bytes=6-"), (IF_RANGE, &etag)]).await;
    assert_eq!(rest.status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(rest.text, "6789");
    assert_eq!(rest.headers[CONTENT_RANGE], "bytes 6-9/10");
    let same = download(&server, uri, &[(IF_NONE_MATCH, &etag)]).await;
    assert_eq!(same.status, StatusCode::NOT_MODIFIED);
    let outside = download(&server, uri, &[(RANGE, "bytes=10-")]).await;
    failed(
        &outside,
        StatusCode::RANGE_NOT_SATISFIABLE,
        "RANGE_NOT_SATISFIABLE",
    );
    assert_eq!(outside.headers[CONTENT_RANGE], "bytes */10");

    server.write("inbox/a", "changed");
    let changed = download(&server, uri, &[(RANGE, "bytes=6-"), (IF_RANGE, &etag)]).await;
    assert_eq!(
        (changed.status, changed.text.as_str()),
        (StatusCode::OK, "changed")
    );
}

#[tokio::test]
async fn refuses_every_write_to_a_read_only_share() {
    let server = Server::start().await;
    server.write("archive/kept", "kept");
    server.write("inbox/a", "a");
    let transfer = |source: Value, target: Value| {
        json!({ "source": source, "target": target, "overwrite": true }).to_string()
    };
    let archive = json!({ "share": "archive", "path": "kept" });
    let inbox = json!({ "share": "inbox", "path": "a" });
    let entry = "/api/shares/archive/entry?path=kept";
    let content = "/api/shares/archive/content?path=kept&overwrite=true";
    for (method, uri, body) in [
        (Method::PUT, content, "x".to_owned()),
        (Method::DELETE, entry, String::new()),
        (
            Method::POST,
            "/api/shares/archive/folders",
            json!({ "path": "new" }).to_string(),
        ),
        (
            Method::POST,
            "/api/entries/copy",
            transfer(inbox.clone(), archive.clone()),
        ),
        (
            Method::POST,
            "/api/entries/move",
            transfer(inbox.clone(), archive.clone()),
        ),
        (
            Method::POST,
            "/api/entries/move",
            transfer(archive, json!({ "share": "inbox", "path": "b" })),
        ),
    ] {
        let response = server.owner(method, uri, body).await;
        failed(&response, StatusCode::FORBIDDEN, "FORBIDDEN");
    }
    assert_eq!(server.text("archive/kept"), "kept");
    assert_eq!(server.text("inbox/a"), "a");
}

#[tokio::test]
async fn only_administrators_reach_files() {
    let server = Server::start().await;
    let shares = "/api/shares";
    let nobody = send(
        server.app.clone(),
        request(Method::GET, shares, None, Body::empty()),
    )
    .await;
    failed(&nobody, StatusCode::UNAUTHORIZED, "UNAUTHORIZED");
    let wrong = server.with("wrong", Method::GET, shares, "").await;
    failed(&wrong, StatusCode::UNAUTHORIZED, "UNAUTHORIZED");
    let guest = register(&server.app, "guest").await;
    let guest = server.with(&guest, Method::GET, shares, "").await;
    failed(&guest, StatusCode::FORBIDDEN, "FORBIDDEN");
    let owner = server.owner(Method::GET, shares, "").await;
    assert_eq!(names(&owner), ["archive", "inbox", "open"]);
    assert_eq!(owner.body["items"][0]["access"], "read_only");
}

#[tokio::test]
async fn access_tokens_do_only_what_their_scopes_say() {
    let server = Server::start().await;
    let reader = access_token(&server, &["read"]).await;
    let writer = access_token(&server, &["write"]).await;
    let content = "/api/shares/inbox/content?path=a";

    let refused = server.with(&reader, Method::PUT, content, "a").await;
    failed(&refused, StatusCode::FORBIDDEN, "FORBIDDEN");
    let stored = server.with(&writer, Method::PUT, content, "a").await;
    assert_eq!(stored.status, StatusCode::OK, "{}", stored.text);
    let read = server.with(&reader, Method::GET, content, "").await;
    assert_eq!(read.text, "a");
    let refused = server.with(&writer, Method::GET, content, "").await;
    failed(&refused, StatusCode::FORBIDDEN, "FORBIDDEN");
    let account = server.with(&reader, Method::GET, "/api/auth/me", "").await;
    failed(&account, StatusCode::UNAUTHORIZED, "UNAUTHORIZED");
}

#[tokio::test]
async fn a_listed_network_reaches_its_share_and_nothing_else() {
    let server = Server::start().await;
    let ask =
        |method, uri, peer, host| send(server.app.clone(), anonymous(method, uri, peer, host));
    let shares = ask(Method::GET, "/api/shares", NEIGHBOR, LOCAL).await;
    assert_eq!(names(&shares), ["open"]);
    let stored = ask(
        Method::PUT,
        "/api/shares/open/content?path=a",
        NEIGHBOR,
        LOCAL,
    )
    .await;
    assert_eq!(stored.status, StatusCode::OK, "{}", stored.text);
    let hidden = ask(Method::GET, "/api/shares/inbox/entries", NEIGHBOR, LOCAL).await;
    failed(&hidden, StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
    for uri in ["/api/auth/me", "/api/admin/users"] {
        let account = ask(Method::GET, uri, NEIGHBOR, LOCAL).await;
        failed(&account, StatusCode::UNAUTHORIZED, "UNAUTHORIZED");
    }
    let stranger = ask(Method::GET, "/api/shares", STRANGER, LOCAL).await;
    failed(&stranger, StatusCode::UNAUTHORIZED, "UNAUTHORIZED");
}

#[tokio::test]
async fn a_network_share_ignores_foreign_host_names() {
    let server = Server::start().await;
    for (host, status) in [
        ("localhost:3000", StatusCode::OK),
        ("[::1]:3000", StatusCode::OK),
        ("Files.example.com", StatusCode::OK),
        ("rebound.example.net", StatusCode::UNAUTHORIZED),
        ("192.168.1.2.example.net:3000", StatusCode::UNAUTHORIZED),
    ] {
        let request = anonymous(Method::GET, "/api/shares", NEIGHBOR, host);
        let response = send(server.app.clone(), request).await;
        assert_eq!(response.status, status, "{host}");
    }
}

#[tokio::test]
async fn a_forwarded_address_counts_only_from_a_trusted_proxy() {
    let server = Server::start().await;
    for (peer, forwarded, status) in [
        (PROXY, Some(NEIGHBOR), StatusCode::OK),
        (PROXY, Some(STRANGER), StatusCode::UNAUTHORIZED),
        (PROXY, None, StatusCode::UNAUTHORIZED),
        (STRANGER, Some(NEIGHBOR), StatusCode::UNAUTHORIZED),
        // A proxy inside the network that nobody configured: it may speak for anyone.
        (NEIGHBOR, Some(STRANGER), StatusCode::UNAUTHORIZED),
    ] {
        let mut request = anonymous(Method::GET, "/api/shares", peer, LOCAL);
        if let Some(address) = forwarded {
            request
                .headers_mut()
                .insert("x-forwarded-for", address.parse().expect("header"));
        }
        let response = send(server.app.clone(), request).await;
        assert_eq!(response.status, status, "{peer} for {forwarded:?}");
    }
}

#[tokio::test]
async fn refuses_paths_that_leave_the_share() {
    let server = Server::start().await;
    for path in ["../archive", "%2Fetc%2Fpasswd", "a%2F..%2F..%2Fb", "a%00"] {
        let uri = format!("/api/shares/open/content?path={path}");
        let response = server.owner(Method::GET, &uri, "").await;
        failed(&response, StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
        assert_eq!(response.body["field"], "path");
    }
}

#[tokio::test]
async fn replaces_a_file_only_as_asked() {
    let server = Server::start().await;
    let uri = "/api/shares/inbox/content?path=a";
    let first = server.owner(Method::PUT, uri, "first").await;
    let taken = server.owner(Method::PUT, uri, "x").await;
    failed(&taken, StatusCode::UNPROCESSABLE_ENTITY, "ENTRY_EXISTS");

    let revision = first.body["data"]["revision"].as_str().expect("revision");
    let put = |text: &'static str| {
        let uri = "/api/shares/inbox/content?path=a&overwrite=true";
        let mut request = request(Method::PUT, uri, Some(&server.owner), text);
        request
            .headers_mut()
            .insert(IF_MATCH, format!("\"{revision}\"").parse().expect("header"));
        send(server.app.clone(), request)
    };
    assert_eq!(put("second").await.status, StatusCode::OK);
    let stale = put("third").await;
    failed(&stale, StatusCode::UNPROCESSABLE_ENTITY, "ENTRY_CHANGED");
    assert_eq!(server.text("inbox/a"), "second");
}

#[tokio::test]
async fn a_broken_upload_changes_nothing() {
    let server = Server::start().await;
    let body = Body::from_stream(stream::iter([
        Ok("half"),
        Err(std::io::Error::other("connection lost")),
    ]));
    let response = server
        .owner(Method::PUT, "/api/shares/inbox/content?path=a", body)
        .await;
    failed(&response, StatusCode::BAD_REQUEST, "UPLOAD_INTERRUPTED");
    let folder = server.disk.path().join("inbox");
    assert_eq!(std::fs::read_dir(folder).expect("folder").count(), 0);
}

#[tokio::test]
async fn organizes_files() {
    let server = Server::start().await;
    server.write("archive/a", "a");
    let folder = server
        .owner(
            Method::POST,
            "/api/shares/inbox/folders",
            json!({ "path": "new" }).to_string(),
        )
        .await;
    assert_eq!(folder.status, StatusCode::CREATED, "{}", folder.text);
    assert_eq!(folder.body["data"]["kind"], "folder");

    let copy = json!({
        "source": { "share": "archive", "path": "a" },
        "target": { "share": "inbox", "path": "new/a" },
    });
    let copied = server
        .owner(Method::POST, "/api/entries/copy", copy.to_string())
        .await;
    assert_eq!(
        copied.body["data"]["entry"]["path"], "new/a",
        "{}",
        copied.text
    );
    let rename = json!({
        "source": { "share": "inbox", "path": "new/a" },
        "target": { "share": "inbox", "path": "b" },
    });
    let renamed = server
        .owner(Method::POST, "/api/entries/move", rename.to_string())
        .await;
    assert_eq!(renamed.body["data"]["name"], "b", "{}", renamed.text);
    assert_eq!(server.text("inbox/b"), "a");

    server.write("inbox/new/c", "c");
    let entry = "/api/shares/inbox/entry?path=new";
    let full = server.owner(Method::DELETE, entry, "").await;
    failed(&full, StatusCode::UNPROCESSABLE_ENTITY, "FOLDER_NOT_EMPTY");
    let deleted = server
        .owner(Method::DELETE, &format!("{entry}&recursive=true"), "")
        .await;
    assert_eq!(deleted.status, StatusCode::NO_CONTENT);
    let gone = server.owner(Method::GET, entry, "").await;
    failed(&gone, StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
}

async fn link(server: &Server, token: &str, body: Value) -> String {
    let answer = server
        .with(token, Method::POST, "/api/downloads", body.to_string())
        .await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.text);
    answer.body["data"]["url"].as_str().expect("url").to_owned()
}

#[tokio::test]
async fn a_download_link_opens_one_file_until_its_owner_signs_out() {
    let server = Server::start().await;
    server.write("archive/a b&c.txt", "hello");
    server.write("archive/other.txt", "secret");
    let wanted = json!({ "device": null, "share": "archive", "path": "a b&c.txt" });
    let url = link(&server, &server.owner, wanted).await;
    let open = async |method: Method, uri: &str| {
        let request = anonymous(method, uri, STRANGER, "files.example.com");
        send(server.app.clone(), request).await
    };

    let file = open(Method::GET, &url).await;
    assert_eq!((file.status, file.text.as_str()), (StatusCode::OK, "hello"));
    let other = url.replace("a%20b%26c.txt", "other.txt");
    assert_ne!(other, url);
    for (method, uri) in [
        (Method::GET, other.as_str()),
        (Method::PUT, &url),
        (Method::GET, "/api/shares/archive/content?path=other.txt"),
    ] {
        let answer = open(method, uri).await;
        assert_eq!(answer.status, StatusCode::UNAUTHORIZED, "{uri}");
    }

    let out = server.owner(Method::POST, "/api/auth/logout", "").await;
    assert_eq!(out.status, StatusCode::NO_CONTENT);
    let late = open(Method::GET, &url).await;
    assert_eq!(late.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_neighbor_gets_a_link_without_a_ticket() {
    let server = Server::start().await;
    server.write("open/a.txt", "hello");
    let mut ask = anonymous(Method::POST, "/api/downloads", NEIGHBOR, LOCAL);
    *ask.body_mut() =
        Body::from(json!({ "device": null, "share": "open", "path": "a.txt" }).to_string());
    let answer = send(server.app.clone(), ask).await;
    assert_eq!(
        answer.body["data"]["url"],
        "/api/shares/open/content?path=a.txt"
    );
}

#[tokio::test]
async fn searches_counts_and_tells_how_full_the_disks_are() {
    let server = Server::start().await;
    for path in ["Trips/Beach Day.mp4", "Trips/notes.txt", "beach.txt"] {
        let folder = server.disk.path().join("inbox/Trips");
        std::fs::create_dir_all(folder).expect("folder");
        server.write(&format!("inbox/{path}"), "x");
    }
    let listed = server
        .owner(Method::GET, "/api/shares/inbox/entries", "")
        .await;
    assert_eq!(listed.body["items"][0]["items"], 2, "{}", listed.text);
    assert_eq!(listed.body["items"][1]["items"], Value::Null);

    let uri = "/api/shares/inbox/search?text=BEACH";
    let found = server.owner(Method::GET, uri, "").await;
    let data = &found.body["data"];
    assert_eq!(data["complete"], true, "{}", found.text);
    assert_eq!(data["items"][0]["path"], "beach.txt");
    assert_eq!(data["items"][1]["path"], "Trips/Beach Day.mp4");
    let below = server
        .owner(Method::GET, &format!("{uri}&path=Trips"), "")
        .await;
    assert_eq!(
        below.body["data"]["items"].as_array().map(Vec::len),
        Some(1)
    );
    let hidden = send(
        server.app.clone(),
        anonymous(Method::GET, uri, NEIGHBOR, LOCAL),
    )
    .await;
    failed(&hidden, StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");

    let disks = server.owner(Method::GET, "/api/disks", "").await;
    let shares = &disks.body["items"][0]["shares"];
    assert_eq!(
        *shares,
        json!(["archive", "inbox", "open"]),
        "{}",
        disks.text
    );
    let own = anonymous(Method::GET, "/api/disks", NEIGHBOR, LOCAL);
    let own = send(server.app.clone(), own).await;
    assert_eq!(own.body["items"][0]["shares"], json!(["open"]));
}

#[tokio::test]
async fn only_the_owner_sees_how_the_server_is_set_up() {
    let server = Server::start().await;
    let seen = server.owner(Method::GET, "/api/server", "").await;
    let data = &seen.body["data"];
    assert_eq!(
        (&data["name"], &data["uploadsKeptDays"]),
        (&json!("Attic"), &json!(7))
    );
    let folder = server.disk.path().join("open").display().to_string();
    assert_eq!(
        data["shares"][2],
        json!({ "name": "open", "access": "read_write", "folder": folder, "networks": ["192.168.1.0/24"] })
    );
    let neighbor = anonymous(Method::GET, "/api/server", NEIGHBOR, LOCAL);
    let neighbor = send(server.app.clone(), neighbor).await;
    assert_eq!(neighbor.body["data"]["name"], "Attic");
    assert_eq!(neighbor.body["data"]["shares"], json!([]));
    let stranger = anonymous(Method::GET, "/api/server", STRANGER, LOCAL);
    let stranger = send(server.app.clone(), stranger).await;
    assert_eq!(stranger.status, StatusCode::UNAUTHORIZED);
}
