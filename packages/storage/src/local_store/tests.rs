use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};

use bytes::Bytes;
use futures_util::{TryStreamExt, stream};
use tempfile::TempDir;

use super::*;

/// Two shares, `inbox` and `archive`, and a folder `outside` next to them.
struct Disk {
    folder: TempDir,
    store: LocalStore,
}

impl Disk {
    fn new() -> Self {
        let folder = tempfile::tempdir().expect("folder");
        let roots = ["archive", "inbox"].map(|name| {
            let path = folder.path().join(name);
            fs::create_dir(&path).expect("share");
            (ShareName::parse(name).expect("name"), path)
        });
        fs::create_dir(folder.path().join("outside")).expect("outside");
        fs::write(folder.path().join("outside/secret"), "secret").expect("secret");
        Self {
            folder,
            store: LocalStore::new(BTreeMap::from(roots)),
        }
    }

    fn path(&self, path: &str) -> PathBuf {
        self.folder.path().join(path)
    }

    fn text(&self, path: &str) -> String {
        fs::read_to_string(self.path(path)).expect("readable")
    }

    fn names(&self, path: &str) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(self.path(path))
            .expect("folder")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .into_string()
                    .expect("name")
            })
            .collect();
        names.sort();
        names
    }
}

/// `inbox/a/b` is the path `a/b` in the share `inbox`.
fn place(path: &str) -> Place {
    let (share, path) = path.split_once('/').unwrap_or((path, ""));
    Place::new(
        ShareName::parse(share).expect("share"),
        EntryPath::parse(path).expect("path"),
    )
}

fn content(chunks: &[&'static str]) -> ByteStream {
    let chunks: Vec<_> = chunks
        .iter()
        .map(|chunk| Ok(Bytes::from_static(chunk.as_bytes())))
        .collect();
    Box::pin(stream::iter(chunks))
}

fn code<T>(result: DomainResult<T>) -> String {
    match result {
        Ok(_) => "OK".to_owned(),
        Err(error) => error.code().to_owned(),
    }
}

async fn read(file: Box<dyn OpenFile>, range: Range<u64>) -> String {
    let chunks: Vec<Bytes> = file.read(range).try_collect().await.expect("read");
    String::from_utf8(chunks.concat()).expect("text")
}

#[tokio::test]
async fn writes_a_file_and_reads_part_of_it() {
    let disk = Disk::new();
    let entry = disk
        .store
        .write(
            &place("inbox/a.txt"),
            content(&["hello ", "world"]),
            Replace::Never,
        )
        .await
        .expect("written");
    assert_eq!((entry.kind, entry.size), (EntryKind::File, 11));
    assert_eq!(disk.names("inbox"), ["a.txt"]);

    let file = disk.store.open(&place("inbox/a.txt")).await.expect("open");
    assert_eq!(file.entry(), &entry);
    assert_eq!(read(file, 6..11).await, "world");
}

#[tokio::test]
async fn an_interrupted_write_leaves_nothing_behind() {
    let disk = Disk::new();
    fs::write(disk.path("inbox/a.txt"), "old").expect("old");
    let broken: ByteStream = Box::pin(stream::iter([
        Ok(Bytes::from_static(b"new")),
        Err(io::Error::from(io::ErrorKind::UnexpectedEof)),
    ]));
    let result = disk
        .store
        .write(&place("inbox/a.txt"), broken, Replace::Always)
        .await;
    assert_eq!(code(result), "UPLOAD_INTERRUPTED");
    assert_eq!(disk.names("inbox"), ["a.txt"]);
    assert_eq!(disk.text("inbox/a.txt"), "old");
}

#[tokio::test]
async fn replaces_only_what_the_caller_allows() {
    let disk = Disk::new();
    let target = place("inbox/a.txt");
    let write = |text, replace| disk.store.write(&target, content(&[text]), replace);

    let first = write("first", Replace::Never).await.expect("new");
    assert_eq!(code(write("x", Replace::Never).await), "ENTRY_EXISTS");
    let second = write("second", Replace::Revision(first.revision.clone()))
        .await
        .expect("unchanged since");
    assert_ne!(first.revision, second.revision);
    let stale = write("x", Replace::Revision(first.revision)).await;
    assert_eq!(code(stale), "ENTRY_CHANGED");
    assert_eq!(disk.text("inbox/a.txt"), "second");
    write("third", Replace::Always).await.expect("replaced");
    assert_eq!(disk.text("inbox/a.txt"), "third");

    fs::create_dir(disk.path("inbox/folder")).expect("folder");
    let folder = disk
        .store
        .write(&place("inbox/folder"), content(&["x"]), Replace::Always)
        .await;
    assert_eq!(code(folder), "WRONG_ENTRY_KIND");
    assert_eq!(disk.names("inbox"), ["a.txt", "folder"]);
}

#[tokio::test]
async fn links_cannot_lead_out_of_the_share() {
    let disk = Disk::new();
    symlink("../outside", disk.path("inbox/up")).expect("link");
    symlink(disk.path("outside"), disk.path("inbox/absolute")).expect("link");
    symlink("../outside/secret", disk.path("inbox/file")).expect("link");

    for path in ["inbox/up/secret", "inbox/absolute/secret", "inbox/file"] {
        assert_eq!(
            code(disk.store.open(&place(path)).await),
            "FORBIDDEN",
            "{path}"
        );
    }
    for path in ["inbox/up", "inbox/absolute"] {
        let listed = disk
            .store
            .list(&place(path), PaginationOptions::default())
            .await;
        assert_eq!(code(listed), "FORBIDDEN", "{path}");
        let written = disk
            .store
            .write(
                &place(&format!("{path}/new")),
                content(&["x"]),
                Replace::Never,
            )
            .await;
        assert_eq!(code(written), "FORBIDDEN", "{path}");
        assert_eq!(
            code(
                disk.store
                    .delete(&place(&format!("{path}/secret")), true)
                    .await
            ),
            "FORBIDDEN"
        );
    }

    let link = disk
        .store
        .entry(&place("inbox/file"))
        .await
        .expect("listed");
    assert_eq!((link.kind, link.size), (EntryKind::Other, 0));
    disk.store
        .delete(&place("inbox/up"), true)
        .await
        .expect("only the link goes");
    assert_eq!(disk.names("outside"), ["secret"]);
}

#[tokio::test]
async fn follows_links_that_stay_in_the_share() {
    let disk = Disk::new();
    fs::write(disk.path("inbox/a.txt"), "a").expect("file");
    symlink("a.txt", disk.path("inbox/link")).expect("link");
    let entry = disk.store.entry(&place("inbox/link")).await.expect("entry");
    assert_eq!((entry.kind, entry.size), (EntryKind::File, 1));
    assert!(entry.is_link);
    let file = disk.store.open(&place("inbox/link")).await.expect("open");
    assert_eq!(read(file, 0..1).await, "a");
}

#[tokio::test]
async fn lists_folders_first_and_hides_unfinished_files() {
    let disk = Disk::new();
    for name in ["b.txt", "A.txt", ".fileso-part-1"] {
        fs::write(disk.path("inbox").join(name), "x").expect("file");
    }
    fs::create_dir(disk.path("inbox/z")).expect("folder");
    let page = |limit, offset| {
        let store = disk.store.clone();
        async move {
            let page = store
                .list(&place("inbox"), PaginationOptions { limit, offset })
                .await
                .expect("listed");
            let names: Vec<String> = page
                .items
                .iter()
                .map(|entry| entry.path.to_string())
                .collect();
            (names, page.total)
        }
    };
    assert_eq!(
        page(10, 0).await,
        (vec!["z".into(), "A.txt".into(), "b.txt".into()], 3)
    );
    assert_eq!(page(1, 1).await, (vec!["A.txt".into()], 3));
}

#[tokio::test]
async fn copies_a_folder_with_times_and_permissions() {
    let disk = Disk::new();
    fs::create_dir_all(disk.path("inbox/src/deep")).expect("folders");
    fs::write(disk.path("inbox/src/deep/run"), "#!").expect("file");
    fs::set_permissions(
        disk.path("inbox/src/deep/run"),
        fs::Permissions::from_mode(0o750),
    )
    .expect("mode");
    symlink("deep/run", disk.path("inbox/src/link")).expect("link");

    let copied = disk
        .store
        .copy(&place("inbox/src"), &place("archive/dst"), Replace::Never)
        .await
        .expect("copied");
    assert_eq!((copied.entry.kind, copied.skipped), (EntryKind::Folder, 1));
    assert_eq!(disk.text("archive/dst/deep/run"), "#!");
    let (source, target) = (
        fs::metadata(disk.path("inbox/src/deep/run")).expect("source"),
        fs::metadata(disk.path("archive/dst/deep/run")).expect("target"),
    );
    assert_eq!(target.permissions().mode() & 0o777, 0o750);
    assert_eq!(
        source.modified().expect("time"),
        target.modified().expect("time")
    );

    let again = disk
        .store
        .copy(&place("inbox/src"), &place("archive/dst"), Replace::Always)
        .await;
    assert_eq!(code(again), "WRONG_ENTRY_KIND");
    assert_eq!(disk.names("archive"), ["dst"]);
}

#[tokio::test]
async fn moves_between_shares_without_replacing() {
    let disk = Disk::new();
    fs::write(disk.path("inbox/a"), "a").expect("file");
    fs::write(disk.path("archive/taken"), "kept").expect("file");
    let taken = disk
        .store
        .rename(&place("inbox/a"), &place("archive/taken"), Replace::Never)
        .await;
    assert_eq!(code(taken), "ENTRY_EXISTS");
    assert_eq!(disk.text("archive/taken"), "kept");

    disk.store
        .rename(&place("inbox/a"), &place("archive/a"), Replace::Never)
        .await
        .expect("moved");
    assert_eq!(disk.names("inbox"), Vec::<String>::new());
    assert_eq!(disk.text("archive/a"), "a");

    let missing = disk
        .store
        .rename(&place("inbox/none"), &place("archive/b"), Replace::Never)
        .await
        .expect_err("missing");
    assert_eq!(missing.to_string(), "Entry with id 'none' not found");
}

#[test]
fn moves_to_another_disk_by_copying() {
    let disk = Disk::new();
    fs::create_dir(disk.path("inbox/folder")).expect("folder");
    fs::write(disk.path("inbox/folder/a"), "a").expect("file");
    disk.store
        .move_across(&place("inbox/folder"), &place("archive/b"), &Replace::Never)
        .expect("moved");
    assert_eq!(disk.names("inbox"), Vec::<String>::new());
    assert_eq!(disk.text("archive/b/a"), "a");

    symlink("a", disk.path("archive/b/link")).expect("link");
    let refused =
        disk.store
            .move_across(&place("archive/b"), &place("inbox/back"), &Replace::Never);
    assert_eq!(code(refused), "MOVE_NOT_POSSIBLE");
    assert_eq!(disk.names("archive/b"), ["a", "link"]);
    assert_eq!(disk.names("inbox"), Vec::<String>::new());
}

#[tokio::test]
async fn deletes_a_full_folder_only_when_asked() {
    let disk = Disk::new();
    disk.store
        .create_folder(&place("inbox/a"))
        .await
        .expect("created");
    assert_eq!(
        code(disk.store.create_folder(&place("inbox/a")).await),
        "ENTRY_EXISTS"
    );
    assert_eq!(
        code(disk.store.create_folder(&place("inbox/none/b")).await),
        "ENTITY_NOT_FOUND"
    );
    fs::write(disk.path("inbox/a/b"), "b").expect("file");
    assert_eq!(
        code(disk.store.delete(&place("inbox/a"), false).await),
        "FOLDER_NOT_EMPTY"
    );
    disk.store
        .delete(&place("inbox/a"), true)
        .await
        .expect("deleted");
    assert_eq!(disk.names("inbox"), Vec::<String>::new());
}

#[tokio::test]
async fn opens_only_files() {
    let disk = Disk::new();
    let pipe = disk.path("inbox/pipe");
    rustix::fs::mkfifoat(rustix::fs::CWD, &pipe, 0o600.into()).expect("pipe");
    for path in ["inbox/pipe", "inbox"] {
        assert_eq!(
            code(disk.store.open(&place(path)).await),
            "WRONG_ENTRY_KIND"
        );
    }
}

#[tokio::test]
async fn reports_a_share_whose_disk_is_gone() {
    let disk = Disk::new();
    fs::remove_dir(disk.path("archive")).expect("removed");
    assert_eq!(
        disk.store.unavailable(),
        [ShareName::parse("archive").expect("name")]
    );
    assert_eq!(
        code(disk.store.entry(&place("archive")).await),
        "SHARE_UNAVAILABLE"
    );
}

#[tokio::test]
async fn counts_what_folders_hold_without_hidden_entries() {
    let disk = Disk::new();
    fs::create_dir(disk.path("inbox/full")).expect("folder");
    fs::create_dir(disk.path("inbox/empty")).expect("folder");
    for name in ["a", "b", ".hidden"] {
        fs::write(disk.path("inbox/full").join(name), "").expect("file");
    }
    symlink("../../outside", disk.path("inbox/full/out")).expect("link");
    let folders = ["inbox/full", "inbox/empty", "inbox/full/out", "inbox/gone"];
    let counts = disk.store.count(folders.map(place).into()).await;
    assert_eq!(counts, [Some(3), Some(0), None, None]);
}

#[tokio::test]
async fn tells_how_full_the_disk_of_a_share_is() {
    let disk = Disk::new();
    let [archive, inbox] = ["archive", "inbox"].map(|name| place(name).share);
    let first = disk
        .store
        .disk(&archive)
        .await
        .expect("disk")
        .expect("known");
    let second = disk.store.disk(&inbox).await.expect("disk").expect("known");
    assert_eq!(first.id, second.id);
    assert!(first.size > 0 && first.free <= first.size);
    fs::remove_dir(disk.path("inbox")).expect("removed");
    assert_eq!(code(disk.store.disk(&inbox).await), "SHARE_UNAVAILABLE");
}
