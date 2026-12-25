//! Requests that a client holds open: access that ended meanwhile stores and changes nothing.

use axum::http::{Method, StatusCode};
use serde_json::json;

use crate::helpers::testing::{Server, request, send};

#[tokio::test]
async fn a_held_upload_stores_nothing_after_signing_out() {
    for uri in [
        "/api/shares/inbox/content?path=late.txt",
        "/dav/inbox/late.txt",
    ] {
        let server = Server::start().await;
        server.held("PUT", uri, &[], "late").await;
        assert!(!server.disk.path().join("inbox/late.txt").exists(), "{uri}");
    }
}

#[tokio::test]
async fn a_held_part_does_not_finish_its_upload() {
    let server = Server::start().await;
    let created = {
        let mut request = request(Method::POST, "/api/uploads", Some(&server.owner), "");
        for (name, value) in [
            ("tus-resumable", "1.0.0"),
            ("upload-length", "4"),
            // `inbox` and `late.txt`
            ("upload-metadata", "share aW5ib3g=,path bGF0ZS50eHQ="),
        ] {
            let value = value.parse().expect("header");
            request.headers_mut().insert(name, value);
        }
        send(server.app.clone(), request).await
    };
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.text);
    let uri = created.headers["location"].to_str().expect("text");
    let headers = [
        ("tus-resumable", "1.0.0"),
        ("content-type", "application/offset+octet-stream"),
        ("upload-offset", "0"),
    ];
    server.held("PATCH", uri, &headers, "late").await;
    assert!(!server.disk.path().join("inbox/late.txt").exists());
}

#[tokio::test]
async fn a_held_change_does_nothing_after_signing_out() {
    let server = Server::start().await;
    let folder = json!({ "path": "late" }).to_string();
    server
        .held("POST", "/api/shares/inbox/folders", &[], &folder)
        .await;
    assert!(!server.disk.path().join("inbox/late").exists());

    for (method, headers) in [
        ("DELETE", &[][..]),
        ("MOVE", &[("destination", "/dav/inbox/moved.txt")][..]),
        ("COPY", &[("destination", "/dav/inbox/moved.txt")][..]),
    ] {
        let server = Server::start().await;
        server.write("inbox/kept.txt", "kept");
        server
            .held(method, "/dav/inbox/kept.txt", headers, "body")
            .await;
        assert_eq!(server.text("inbox/kept.txt"), "kept", "{method}");
        assert!(!server.disk.path().join("inbox/moved.txt").exists());
    }
}
