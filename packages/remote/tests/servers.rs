//! The same story on every kind of server. `scripts/test-remote.sh` starts them.

use std::sync::Arc;

use bytes::Bytes;
use fileso_core::{
    ByteStream, DomainError, EntryKind, EntryPath, FileStore, PaginationOptions, Part, PartStore,
    Place, Replace, ShareName,
};
use fileso_remote::{Destination, Protocol, Remote, RemoteStore, WebAddress, connect, roots};
use futures_util::{TryStreamExt, stream};
use uuid::Uuid;

const PAGE: PaginationOptions = PaginationOptions {
    limit: 100,
    offset: 0,
};

fn place(path: &str) -> Place {
    let share = ShareName::parse("files").expect("share");
    Place::new(share, EntryPath::parse(path).expect("path"))
}

fn destination(protocol: Protocol, port: u16, folder: &str) -> Destination {
    Destination {
        protocol,
        host: "localhost".to_owned(),
        port,
        folder: folder.to_owned(),
        user: "tester".to_owned(),
        password: "pass word".to_owned(),
        fingerprint: None,
    }
}

fn open(destination: &Destination) -> Arc<dyn Remote> {
    connect(destination.clone(), roots()).expect("valid destination")
}

fn content(bytes: &[u8]) -> ByteStream {
    let parts: Vec<_> = bytes
        .chunks(100_000)
        .map(|part| Ok(Bytes::copy_from_slice(part)))
        .collect();
    Box::pin(stream::iter(parts))
}

fn sample(length: usize) -> Vec<u8> {
    let numbers = (0..length).map(|index| (index * 31 + index / 251) % 256);
    numbers
        .map(|number| u8::try_from(number).expect("small"))
        .collect()
}

async fn read(store: &RemoteStore, path: &str, from: usize, until: usize) -> Vec<u8> {
    let file = store.open(&place(path)).await.expect("opens");
    let parts: Vec<Bytes> = file
        .read(from as u64..until as u64)
        .try_collect()
        .await
        .expect("reads");
    parts.concat()
}

async fn names(store: &RemoteStore, path: &str) -> Vec<String> {
    let listed = store.list(&place(path), PAGE).await.expect("lists");
    let names = listed
        .items
        .iter()
        .map(|entry| entry.path.name().to_owned());
    names.collect()
}

fn code<T>(result: Result<T, DomainError>) -> String {
    result
        .err()
        .map_or_else(String::new, |error| error.code().to_owned())
}

/// Means something in a URL, a shell or a listing.
const ODD_NAME: &str = "Grüße #1 100% & more.bin";

fn below(root: &str, path: &str) -> String {
    format!("{root}/{path}")
}

/// Everything the routes ask of a store.
async fn story(destination: Destination) {
    let remote = open(&destination);
    let resumes = remote.resumes();
    let store = RemoteStore::new(remote);
    let root = format!("story {}", Uuid::new_v4());

    store.create_folder(&place(&root)).await.expect("folder");
    let again = store.create_folder(&place(&root)).await;
    assert_eq!(code(again), "ENTRY_EXISTS");

    writes(&store, &root).await;
    moves(&store, &root, resumes).await;
    misses(&store, &root).await;
    resumed(&store, &root, resumes).await;
}

async fn writes(store: &RemoteStore, root: &str) {
    let name = below(root, ODD_NAME);
    let bytes = sample(3_000_000);
    let written = store
        .write(&place(&name), content(&bytes), Replace::Never)
        .await;
    let written = written.expect("writes");
    assert_eq!((written.size, written.kind), (3_000_000, EntryKind::File));
    assert_eq!(read(store, &name, 0, bytes.len()).await, bytes);
    assert_eq!(
        read(store, &name, 1_234_567, 2_000_001).await,
        bytes[1_234_567..2_000_001]
    );
    let opened = store.open(&place(&name)).await.expect("opens");
    assert_eq!(opened.entry().revision, written.revision);
    drop(opened);

    let taken = store
        .write(&place(&name), content(b"x"), Replace::Never)
        .await;
    assert_eq!(code(taken), "ENTRY_EXISTS");
    let stale = Replace::Revision("1-1".to_owned());
    let stale = store.write(&place(&name), content(b"x"), stale).await;
    assert_eq!(code(stale), "ENTRY_CHANGED");
    let current = Replace::Revision(written.revision);
    let replaced = store.write(&place(&name), content(b"new"), current).await;
    assert_eq!(replaced.expect("replaces").size, 3);
    assert_eq!(read(store, &name, 0, 3).await, b"new");
    let folder = store
        .write(&place(root), content(b"x"), Replace::Always)
        .await;
    assert_eq!(code(folder), "WRONG_ENTRY_KIND");
}

async fn moves(store: &RemoteStore, root: &str, resumes: bool) {
    let at = |path: &str| below(root, path);
    let name = at(ODD_NAME);
    let empty = store
        .write(&place(&at("empty")), content(b""), Replace::Never)
        .await;
    assert_eq!(empty.expect("writes").size, 0);
    assert!(read(store, &at("empty"), 0, 0).await.is_empty());

    store
        .create_folder(&place(&at("Zoo")))
        .await
        .expect("folder");
    store
        .create_folder(&place(&at("Zoo/deep")))
        .await
        .expect("folder");
    let moved = store
        .rename(
            &place(&at("empty")),
            &place(&at("Zoo/deep/moved")),
            Replace::Never,
        )
        .await;
    assert_eq!(moved.expect("moves").path.name(), "moved");
    assert_eq!(names(store, root).await, ["Zoo", ODD_NAME]);
    let missing = store
        .rename(&place(&at("nothing")), &place(&at("else")), Replace::Never)
        .await;
    assert_eq!(code(missing), "ENTITY_NOT_FOUND");
    let taken = store
        .rename(&place(&name), &place(&at("Zoo/deep/moved")), Replace::Never)
        .await;
    assert_eq!(code(taken), "ENTRY_EXISTS");
    let replaced = store
        .rename(
            &place(&name),
            &place(&at("Zoo/deep/moved")),
            Replace::Always,
        )
        .await;
    assert_eq!(replaced.expect("replaces").size, 3);
    let renamed = store
        .rename(&place(&at("Zoo")), &place(&at("Ark")), Replace::Never)
        .await;
    assert_eq!(renamed.expect("renames").kind, EntryKind::Folder);

    let copied = store
        .copy(&place(&at("Ark")), &place(&at("Copy")), Replace::Never)
        .await;
    if resumes {
        assert_eq!(code(copied), "COPY_NOT_SUPPORTED");
    } else {
        copied.expect("copies");
        assert_eq!(read(store, &at("Copy/deep/moved"), 0, 3).await, b"new");
    }
}

async fn misses(store: &RemoteStore, root: &str) {
    let at = |path: &str| below(root, path);
    assert_eq!(
        code(store.entry(&place(&at("nothing"))).await),
        "ENTITY_NOT_FOUND"
    );
    assert_eq!(
        code(store.list(&place(&at("nothing")), PAGE).await),
        "ENTITY_NOT_FOUND"
    );
    assert_eq!(
        code(store.delete(&place(&at("nothing")), false).await),
        "ENTITY_NOT_FOUND"
    );
    assert_eq!(
        code(store.delete(&place(&at("Ark")), false).await),
        "FOLDER_NOT_EMPTY"
    );
}

async fn resumed(store: &RemoteStore, root: &str, resumes: bool) {
    let at = |path: &str| below(root, path);
    let new = place(&at("Ark/part.bin"));
    let checked = store.check(&new, 1000, &Replace::Never).await;
    if resumes {
        checked.expect("has room");
        parts(store, &new).await;
    } else {
        assert_eq!(code(checked), "UPLOADS_NOT_RESUMABLE");
    }

    store.delete(&place(root), true).await.expect("deletes");
    assert_eq!(code(store.entry(&place(root)).await), "ENTITY_NOT_FOUND");
}

/// An upload that breaks off twice.
async fn parts(store: &RemoteStore, target: &Place) {
    let bytes = sample(700_000);
    let part = Part {
        id: Uuid::new_v4(),
        folder: Place::new(target.share.clone(), target.path.parent()),
    };
    let send = async |from: usize, until: usize, synced: usize| {
        let mut open = store.open_part(&part, from as u64).await.expect("opens");
        for chunk in bytes[from..synced].chunks(60_000) {
            open.write(Bytes::copy_from_slice(chunk))
                .await
                .expect("writes");
        }
        open.sync().await.expect("syncs");
        for chunk in bytes[synced..until].chunks(60_000) {
            open.write(Bytes::copy_from_slice(chunk))
                .await
                .expect("writes");
        }
    };
    // Nobody knows how much of the bytes after a sync arrived.
    send(0, 300_000, 200_000).await;
    send(200_000, 450_000, 400_000).await;
    send(400_000, 700_000, 700_000).await;
    let gone = store.open_part(&part, 700_001).await;
    assert_eq!(code(gone), "ENTITY_NOT_FOUND");
    let parent = target.path.parent();
    assert_eq!(
        names(store, parent.as_str()).await,
        ["deep"],
        "a part stays hidden"
    );
    let published = store.publish(&part, target, &Replace::Never).await;
    assert_eq!(published.expect("publishes").size, 700_000);
    assert_eq!(read(store, target.path.as_str(), 0, 700_000).await, bytes);

    drop(store.open_part(&part, 0).await.expect("opens"));
    store.discard(&part).await.expect("discards");
    store.discard(&part).await.expect("nothing left to discard");
}

/// What the server identifies itself with, as a person would accept it.
async fn accept(mut destination: Destination) -> Destination {
    let refused = RemoteStore::new(open(&destination)).entry(&place("")).await;
    let refused = refused.expect_err("nobody vouches for it");
    assert_eq!(refused.code(), "REMOTE_NOT_TRUSTED");
    let context = refused.context();
    assert_eq!(context["changed"], false);
    destination.fingerprint = context["fingerprint"].as_str().map(str::to_owned);

    let other = Destination {
        fingerprint: Some("another".to_owned()),
        ..destination.clone()
    };
    let changed = RemoteStore::new(open(&other)).entry(&place("")).await;
    assert_eq!(changed.expect_err("changed").context()["changed"], true);
    destination
}

async fn refuses_wrong_passwords(destination: &Destination) {
    let wrong = Destination {
        password: "wrong".to_owned(),
        ..destination.clone()
    };
    let refused = RemoteStore::new(open(&wrong)).entry(&place("")).await;
    assert_eq!(code(refused), "REMOTE_SIGN_IN_FAILED");
}

#[tokio::test]
async fn sftp() {
    let destination = accept(destination(Protocol::Sftp, 2222, "/srv/remote/sftp")).await;
    refuses_wrong_passwords(&destination).await;
    let home = Destination {
        folder: String::new(),
        ..destination.clone()
    };
    names(&RemoteStore::new(open(&home)), "").await;
    story(destination).await;
}

#[tokio::test]
async fn sftp_leaves_the_target_of_a_link_alone() {
    let destination = accept(destination(Protocol::Sftp, 2222, "/srv/remote")).await;
    let store = RemoteStore::new(open(&destination));
    // `start.sh` made it: a folder with a link to a folder with a file.
    let listed = store.list(&place("links"), PAGE).await.expect("lists");
    let kinds = listed.items.iter().map(|entry| (entry.kind, entry.is_link));
    assert_eq!(kinds.collect::<Vec<_>>(), [(EntryKind::Folder, true)]);
    store.delete(&place("links"), true).await.expect("deletes");
    assert_eq!(names(&store, "kept").await, ["file"]);
}

#[tokio::test]
async fn smb() {
    let share = |share: &str| Protocol::Smb {
        share: share.to_owned(),
    };
    let files = destination(share("files"), 4450, "");
    refuses_wrong_passwords(&files).await;
    let missing = RemoteStore::new(open(&destination(share("none"), 4450, "")));
    assert_eq!(
        code(missing.entry(&place("")).await),
        "REMOTE_FOLDER_NOT_FOUND"
    );
    let fixed = RemoteStore::new(open(&destination(share("fixed"), 4450, "")));
    assert_eq!(code(fixed.create_folder(&place("new")).await), "FORBIDDEN");
    story(files).await;
}

#[tokio::test]
async fn ftp() {
    let plain = destination(Protocol::Ftp { encrypted: false }, 2121, "");
    refuses_wrong_passwords(&plain).await;
    let store = RemoteStore::new(open(&plain));
    let injected = store.entry(&place("a\r\nDELE b")).await;
    assert_eq!(code(injected), "VALIDATION_ERROR");
    let encrypted = destination(Protocol::Ftp { encrypted: true }, 2121, "");
    let refused = RemoteStore::new(open(&encrypted)).entry(&place("")).await;
    assert_eq!(code(refused), "REMOTE_NOT_ENCRYPTED");
    story(plain).await;
}

#[tokio::test]
async fn ftps() {
    let destination = accept(destination(Protocol::Ftp { encrypted: true }, 2122, "")).await;
    refuses_wrong_passwords(&destination).await;
    story(destination).await;
}

fn web(address: &str) -> Destination {
    let address = WebAddress::parse(address).expect("address");
    destination(Protocol::WebDav { address }, 0, "")
}

#[tokio::test]
async fn webdav() {
    let destination = web("http://localhost:8081/dav");
    refuses_wrong_passwords(&destination).await;
    story(destination).await;
}

#[tokio::test]
async fn webdav_with_its_own_certificate() {
    story(accept(web("https://localhost:8444/dav")).await).await;
}

#[tokio::test]
async fn tells_when_nobody_answers() {
    let nobody = destination(Protocol::Sftp, 1, "");
    let refused = RemoteStore::new(open(&nobody)).entry(&place("")).await;
    assert_eq!(code(refused), "REMOTE_UNREACHABLE");
}
