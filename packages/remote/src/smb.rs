use std::ops::Range;
use std::sync::Arc;
use std::time::SystemTime;

use async_trait::async_trait;
use bytes::Bytes;
use fileso_core::ByteStream;
use futures_util::{StreamExt, stream};
use smb2::{
    ClientConfig, Error, ErrorKind, FileReader, FileWriter, RenameOptions, SmbClient, Tree,
};
use tokio::sync::Mutex;

use crate::destination::{Destination, below};
use crate::failure::Failure;
use crate::remote::{Content, Node, NodeKind, Outcome, Remote, Writer};
use crate::session::{CONNECT, SILENCE, Shared, dial, within};

const BLOCK: u64 = 1024 * 1024;
/// Requests on the way at once, so a slow answer does not hold up the next.
const AHEAD: usize = 4;

pub struct Smb {
    destination: Destination,
    share: String,
    shared: Shared<Session>,
}

/// Opened files work on their own. Everything else is quick and takes turns.
type Session = Mutex<(SmbClient, Tree)>;

impl Smb {
    pub fn new(destination: Destination, share: String) -> Self {
        Self {
            destination,
            share,
            shared: Shared::new(),
        }
    }

    async fn connect(&self) -> Outcome<Session> {
        let Destination {
            host,
            port,
            user,
            password,
            ..
        } = &self.destination;
        // Tells an unreachable server from one that does not speak SMB.
        drop(dial(host, *port).await?);
        let (domain, username) = user.split_once('\\').unwrap_or(("", user));
        let config = ClientConfig {
            addr: if host.contains(':') {
                format!("[{host}]:{port}")
            } else {
                format!("{host}:{port}")
            },
            timeout: CONNECT,
            username: username.to_owned(),
            password: password.clone(),
            domain: domain.to_owned(),
            auto_reconnect: false,
            response_timeout: Some(SILENCE),
            ..ClientConfig::default()
        };
        let connected = async {
            let mut client = SmbClient::connect(config).await?;
            let tree = client.connect_share(&self.share).await?;
            Ok(Mutex::new((client, tree)))
        };
        within(CONNECT, connected).await
    }

    fn path(&self, path: &str) -> String {
        below(self.destination.folder.trim_matches('/'), path)
    }

    async fn run<R, F>(&self, again: bool, work: impl Fn(Arc<Session>) -> F) -> Outcome<R>
    where
        F: Future<Output = Outcome<R>>,
    {
        self.shared.run(again, || self.connect(), work).await
    }
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        match error.kind() {
            ErrorKind::AuthRequired | ErrorKind::GuestSessionRefused => Self::SignIn,
            ErrorKind::AccessDenied => Self::Denied,
            ErrorKind::NotFound => Self::NotFound,
            ErrorKind::AlreadyExists => Self::Exists,
            ErrorKind::SharingViolation => Self::Busy,
            ErrorKind::IsADirectory => Self::WrongKind("file"),
            ErrorKind::NotADirectory => Self::WrongKind("folder"),
            ErrorKind::DiskFull => Self::Full,
            ErrorKind::InvalidName => Self::BadName,
            ErrorKind::HostLookupFailed => Self::unreachable(error),
            ErrorKind::ConnectionLost
            | ErrorKind::TimedOut
            | ErrorKind::SessionExpired
            | ErrorKind::Io => Self::lost(error),
            _ => Self::Refused(error.to_string()),
        }
    }
}

fn node(name: &str, folder: bool, link: bool, size: u64, modified: Option<SystemTime>) -> Node {
    let kind = match (link, folder) {
        (true, _) => NodeKind::Link,
        (false, true) => NodeKind::Folder,
        (false, false) => NodeKind::File,
    };
    Node {
        name: name.to_owned(),
        kind,
        size,
        modified,
        tag: None,
    }
}

struct SmbContent(FileReader);

impl Content for SmbContent {
    fn read(self: Box<Self>, range: Range<u64>) -> ByteStream {
        let file = Arc::new(self.0);
        let step = usize::try_from(BLOCK).unwrap_or(1);
        let blocks = stream::iter((range.start..range.end).step_by(step))
            .map(move |start| {
                let (file, length) = (file.clone(), BLOCK.min(range.end - start));
                async move {
                    let data = file.read_at(start, length).await;
                    let data = data.map_err(std::io::Error::other)?;
                    if data.len() as u64 == length {
                        Ok(Bytes::from(data))
                    } else {
                        Err(std::io::ErrorKind::UnexpectedEof.into())
                    }
                }
            })
            .buffered(AHEAD);
        Box::pin(blocks)
    }
}

struct SmbWriter(FileWriter);

#[async_trait]
impl Writer for SmbWriter {
    async fn write(&mut self, bytes: Bytes) -> Outcome<()> {
        Ok(self.0.write_chunk(&bytes).await?)
    }

    async fn sync(&mut self) -> Outcome<()> {
        self.0.flush_checkpoint().await?;
        Ok(())
    }

    async fn finish(self: Box<Self>) -> Outcome<()> {
        self.0.finish().await?;
        Ok(())
    }
}

#[async_trait]
impl Remote for Smb {
    async fn stat(&self, path: &str) -> Outcome<Node> {
        let name = path.rsplit('/').next().unwrap_or_default();
        let path = &self.path(path);
        self.run(true, |session| async move {
            let (client, tree) = &mut *session.lock().await;
            let info = client.stat(tree, path).await?;
            let modified = info.modified.to_system_time();
            // Asked about directly, a link that the server does not follow cannot be opened.
            let node = node(name, info.is_directory, false, info.size, modified);
            Ok(match info.is_link() {
                true => Node {
                    kind: NodeKind::Other,
                    ..node
                },
                false => node,
            })
        })
        .await
    }

    async fn list(&self, path: &str) -> Outcome<Vec<Node>> {
        let path = &self.path(path);
        self.run(true, |session| async move {
            let (client, tree) = &mut *session.lock().await;
            let entries = client.list_directory(tree, path).await?;
            let nodes = entries.iter().map(|entry| {
                let modified = entry.modified.to_system_time();
                let (folder, link) = (entry.is_directory, entry.is_link());
                node(&entry.name, folder, link, entry.size, modified)
            });
            Ok(nodes
                .filter(|node| node.name != "." && node.name != "..")
                .collect())
        })
        .await
    }

    async fn open(&self, path: &str) -> Outcome<(Node, Box<dyn Content>)> {
        let name = path.rsplit('/').next().unwrap_or_default();
        let path = &self.path(path);
        self.run(true, |session| async move {
            let (client, tree) = &mut *session.lock().await;
            let file = client.open_file_reader(tree, path).await?;
            let info = file.info();
            if info.is_directory {
                return Err(Failure::WrongKind("file"));
            }
            let node = node(
                name,
                false,
                false,
                info.size,
                info.modified.to_system_time(),
            );
            Ok((node, Box::new(SmbContent(file)) as Box<dyn Content>))
        })
        .await
    }

    async fn write(&self, path: &str, offset: u64) -> Outcome<Box<dyn Writer>> {
        let path = &self.path(path);
        self.run(true, |session| async move {
            let (client, tree) = &mut *session.lock().await;
            let file = if offset == 0 {
                client.create_file_writer(tree, path).await?
            } else {
                if client.stat(tree, path).await?.size < offset {
                    return Err(Failure::NotFound);
                }
                client.create_file_writer_at(tree, path, offset).await?
            };
            Ok(Box::new(SmbWriter(file)) as Box<dyn Writer>)
        })
        .await
    }

    async fn create_folder(&self, path: &str) -> Outcome<()> {
        let path = &self.path(path);
        self.run(false, |session| async move {
            let (client, tree) = &mut *session.lock().await;
            Ok(client.create_directory(tree, path).await?)
        })
        .await
    }

    async fn rename(&self, source: &str, target: &str, replace: bool) -> Outcome<()> {
        let (source, target) = (&self.path(source), &self.path(target));
        self.run(false, |session| async move {
            let (client, tree) = &mut *session.lock().await;
            let options = RenameOptions::new().replace_if_exists(replace);
            Ok(client.rename_with(tree, source, target, options).await?)
        })
        .await
    }

    async fn remove_file(&self, path: &str) -> Outcome<()> {
        let path = &self.path(path);
        self.run(false, |session| async move {
            let (client, tree) = &mut *session.lock().await;
            match client.delete_file(tree, path).await {
                Err(error) if error.kind() == ErrorKind::IsADirectory => {
                    Ok(client.delete_link(tree, path).await?)
                }
                result => Ok(result?),
            }
        })
        .await
    }

    async fn remove_folder(&self, path: &str) -> Outcome<()> {
        let path = &self.path(path);
        self.run(false, |session| async move {
            let (client, tree) = &mut *session.lock().await;
            Ok(client.delete_directory(tree, path).await?)
        })
        .await
    }

    async fn free_space(&self, _path: &str) -> Outcome<Option<u64>> {
        self.run(true, |session| async move {
            let (client, tree) = &mut *session.lock().await;
            Ok(Some(client.fs_info(tree).await?.free_bytes))
        })
        .await
    }
}
