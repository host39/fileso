use std::collections::VecDeque;
use std::ops::Range;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, UNIX_EPOCH};

use async_trait::async_trait;
use bytes::Bytes;
use fileso_core::ByteStream;
use futures_util::{StreamExt, stream};
use russh::client::{self, AuthResult, Handle, KeyboardInteractiveAuthResponse};
use russh::keys::{HashAlg, PublicKeyOrCertificate};
use russh_sftp::client::RawSftpSession;
use russh_sftp::client::error::Error;
use russh_sftp::client::rawsession::{Limits, PendingWrite};
use russh_sftp::protocol::{FileAttributes, OpenFlags, SftpHandle, StatusCode};

use crate::destination::{Destination, below};
use crate::failure::{Failure, Identity};
use crate::remote::{Content, Node, NodeKind, Outcome, Remote, Writer};
use crate::session::{CONNECT, SILENCE, Shared, dial, within};

/// The largest request every server must accept.
const BLOCK: u64 = 32 * 1024;
const LARGEST_BLOCK: u64 = 255 * 1024;
/// Requests on the way at once, so a slow answer does not hold up the next.
const AHEAD: usize = 16;

pub struct Sftp {
    destination: Destination,
    shared: Shared<Session>,
}

struct Session {
    sftp: RawSftpSession,
    /// The channel ends with it.
    _ssh: Handle<HostKey>,
    home: String,
    block: u64,
    syncs: bool,
    replaces: bool,
}

impl Sftp {
    pub fn new(destination: Destination) -> Self {
        Self {
            destination,
            shared: Shared::new(),
        }
    }

    async fn connect(&self) -> Outcome<Session> {
        let Destination { host, port, .. } = &self.destination;
        let stream = dial(host, *port).await?;
        within(CONNECT, self.sign_in(stream)).await
    }

    async fn sign_in(&self, stream: tokio::net::TcpStream) -> Outcome<Session> {
        let refused = Arc::new(Mutex::new(None));
        let handler = HostKey {
            pinned: self.destination.fingerprint.clone(),
            refused: refused.clone(),
        };
        let config = client::Config {
            keepalive_interval: Some(SILENCE),
            nodelay: true,
            ..client::Config::default()
        };
        let connected = client::connect_stream(Arc::new(config), stream, handler).await;
        let mut ssh = connected.map_err(|error| {
            let refused = refused.lock().unwrap_or_else(PoisonError::into_inner);
            refused
                .clone()
                .map_or_else(|| Failure::unreachable(error), Failure::NotTrusted)
        })?;
        authenticate(&mut ssh, &self.destination).await?;

        let channel = ssh.channel_open_session().await.map_err(Failure::lost)?;
        let started = channel.request_subsystem(true, "sftp").await;
        started.map_err(Failure::lost)?;
        let mut sftp = RawSftpSession::new(channel.into_stream());
        sftp.set_timeout(SILENCE.as_secs());
        let version = sftp.init().await?;
        let offers = |name: &str| version.extensions.contains_key(name);
        let mut block = BLOCK;
        if offers("limits@openssh.com") {
            let limits = Limits::from(sftp.limits().await?);
            let most = |limit: Option<u64>| limit.unwrap_or(BLOCK).min(LARGEST_BLOCK);
            block = most(limits.read_len).min(most(limits.write_len));
            sftp.set_limits(limits);
        }
        let home = sftp.realpath(".").await?;
        let home = home.files.first().map(|file| file.filename.to_string());
        Ok(Session {
            home: home.unwrap_or_default(),
            block,
            syncs: offers("fsync@openssh.com"),
            replaces: offers("posix-rename@openssh.com"),
            sftp,
            _ssh: ssh,
        })
    }

    async fn run<R, F>(
        &self,
        again: bool,
        path: &str,
        work: impl Fn(Arc<Session>, String) -> F,
    ) -> Outcome<R>
    where
        F: Future<Output = Outcome<R>>,
    {
        let run = |session: Arc<Session>| {
            let path = self.path(&session, path);
            work(session, path)
        };
        self.shared.run(again, || self.connect(), run).await
    }

    /// Relative to the home folder, unless the connection names an absolute one.
    fn path(&self, session: &Session, path: &str) -> String {
        let folder = &self.destination.folder;
        let start = if folder.starts_with('/') {
            folder.clone()
        } else {
            below(&session.home, folder)
        };
        below(&start, path)
    }
}

/// With the password, also when the server asks for it as a question.
async fn authenticate(ssh: &mut Handle<HostKey>, destination: &Destination) -> Outcome<()> {
    let Destination { user, password, .. } = destination;
    let answer = ssh.authenticate_password(user, password).await;
    if let AuthResult::Success = answer.map_err(Failure::lost)? {
        return Ok(());
    }
    let mut state = ssh
        .authenticate_keyboard_interactive_start(user, None)
        .await
        .map_err(Failure::lost)?;
    // Some servers follow up with an empty question.
    for _ in 0..3 {
        let KeyboardInteractiveAuthResponse::InfoRequest { prompts, .. } = &state else {
            break;
        };
        let asks_more = prompts.len() > 1 || prompts.iter().any(|prompt| prompt.echo);
        if asks_more {
            return Err(Failure::SignIn);
        }
        let answers = prompts.iter().map(|_| password.clone()).collect();
        state = ssh
            .authenticate_keyboard_interactive_respond(answers)
            .await
            .map_err(Failure::lost)?;
    }
    match state {
        KeyboardInteractiveAuthResponse::Success => Ok(()),
        _ => Err(Failure::SignIn),
    }
}

struct HostKey {
    pinned: Option<String>,
    refused: Arc<Mutex<Option<Identity>>>,
}

impl client::Handler for HostKey {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        server: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let PublicKeyOrCertificate::PublicKey { key, .. } = server else {
            return Ok(false);
        };
        let fingerprint = key.fingerprint(HashAlg::Sha256).to_string();
        let trusted = self.pinned.as_ref() == Some(&fingerprint);
        if !trusted {
            *self.refused.lock().unwrap_or_else(PoisonError::into_inner) = Some(Identity {
                fingerprint,
                changed: self.pinned.is_some(),
            });
        }
        Ok(trusted)
    }
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        match error {
            Error::Status(status) => match status.status_code {
                StatusCode::NoSuchFile => Self::NotFound,
                StatusCode::PermissionDenied => Self::Denied,
                StatusCode::NoConnection | StatusCode::ConnectionLost => {
                    Self::lost(status.error_message)
                }
                StatusCode::OpUnsupported => Self::Unsupported,
                _ => Self::Refused(status.error_message),
            },
            error => Self::lost(error),
        }
    }
}

fn node(name: &str, attributes: &FileAttributes) -> Node {
    let kind = if attributes.is_dir() {
        NodeKind::Folder
    } else if attributes.is_symlink() {
        NodeKind::Link
    } else if attributes.is_regular() {
        NodeKind::File
    } else {
        NodeKind::Other
    };
    let modified = attributes.mtime.map(u64::from).map(Duration::from_secs);
    Node {
        name: name.to_owned(),
        kind,
        size: attributes.size.unwrap_or_default(),
        modified: modified.map(|since| UNIX_EPOCH + since),
        tag: None,
    }
}

/// An open file on the server, closed when the last user drops it.
struct OpenHandle {
    session: Arc<Session>,
    handle: SftpHandle,
}

impl Drop for OpenHandle {
    fn drop(&mut self) {
        let (session, handle) = (self.session.clone(), self.handle.clone());
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(async move {
                // A dead connection has closed it already.
                let _closed = session.sftp.close(handle).await;
            });
        }
    }
}

struct SftpContent(Arc<OpenHandle>);

impl Content for SftpContent {
    fn read(self: Box<Self>, range: Range<u64>) -> ByteStream {
        let block = self.0.session.block;
        let file = self.0;
        let offsets = (range.start..range.end).step_by(usize::try_from(block).unwrap_or(1));
        let blocks = stream::iter(offsets)
            .map(move |start| read_block(file.clone(), start, range.end.min(start + block)))
            .buffered(AHEAD);
        Box::pin(blocks)
    }
}

/// Servers may answer with less than was asked for.
async fn read_block(file: Arc<OpenHandle>, start: u64, end: u64) -> std::io::Result<Bytes> {
    let mut block = Vec::new();
    loop {
        let offset = start + block.len() as u64;
        if offset >= end {
            return Ok(block.into());
        }
        let length = u32::try_from(end - offset).unwrap_or(u32::MAX);
        let sftp = &file.session.sftp;
        let data = sftp.read(file.handle.clone(), offset, length).await;
        let data = data.map_err(std::io::Error::other)?.data;
        if data.is_empty() {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        if block.is_empty() {
            block = data;
        } else {
            block.extend_from_slice(&data);
        }
    }
}

struct SftpWriter {
    file: OpenHandle,
    offset: u64,
    pending: VecDeque<PendingWrite>,
}

impl SftpWriter {
    async fn settle(&mut self, most: usize) -> Outcome<()> {
        while self.pending.len() > most {
            if let Some(write) = self.pending.pop_front() {
                write.await?;
            }
        }
        Ok(())
    }
}

#[async_trait]
impl Writer for SftpWriter {
    async fn write(&mut self, bytes: Bytes) -> Outcome<()> {
        let block = usize::try_from(self.file.session.block).unwrap_or(1);
        for part in bytes.chunks(block) {
            self.settle(AHEAD - 1).await?;
            let sftp = &self.file.session.sftp;
            let write = sftp.write_nowait(&self.file.handle, self.offset, part)?;
            self.pending.push_back(write);
            self.offset += part.len() as u64;
        }
        Ok(())
    }

    async fn sync(&mut self) -> Outcome<()> {
        self.settle(0).await?;
        if self.file.session.syncs {
            let handle = self.file.handle.clone();
            self.file.session.sftp.fsync(handle).await?;
        }
        Ok(())
    }

    async fn finish(mut self: Box<Self>) -> Outcome<()> {
        self.sync().await
    }
}

#[async_trait]
impl Remote for Sftp {
    async fn stat(&self, path: &str) -> Outcome<Node> {
        let name = path.rsplit('/').next().unwrap_or_default();
        self.run(true, path, |session, path| async move {
            match session.sftp.stat(path.as_str()).await {
                Ok(found) => Ok(node(name, &found.attrs)),
                // A link to nowhere is still there.
                Err(Error::Status(_)) => {
                    let own = session.sftp.lstat(path).await?;
                    Ok(Node {
                        kind: NodeKind::Other,
                        ..node(name, &own.attrs)
                    })
                }
                Err(error) => Err(error.into()),
            }
        })
        .await
    }

    async fn list(&self, path: &str) -> Outcome<Vec<Node>> {
        self.run(true, path, |session, path| async move {
            let handle = session.sftp.opendir(path).await?.handle;
            let folder = OpenHandle {
                session: session.clone(),
                handle,
            };
            let mut nodes = Vec::new();
            loop {
                match session.sftp.readdir(folder.handle.clone()).await {
                    Ok(found) => nodes.extend(found.files.iter().filter_map(|file| {
                        let name = String::from_utf8(file.filename.as_bytes().to_vec()).ok()?;
                        (name != "." && name != "..").then(|| node(&name, &file.attrs))
                    })),
                    Err(Error::Status(status)) if status.status_code == StatusCode::Eof => {
                        return Ok(nodes);
                    }
                    Err(error) => return Err(error.into()),
                }
            }
        })
        .await
    }

    async fn open(&self, path: &str) -> Outcome<(Node, Box<dyn Content>)> {
        let name = path.rsplit('/').next().unwrap_or_default();
        self.run(true, path, |session, path| async move {
            let found = session.sftp.stat(path.as_str()).await?;
            let node = node(name, &found.attrs);
            if node.kind != NodeKind::File {
                return Err(Failure::WrongKind("file"));
            }
            let empty = FileAttributes::empty();
            let opened = session.sftp.open(path, OpenFlags::READ, empty).await?;
            let file = OpenHandle {
                session: session.clone(),
                handle: opened.handle,
            };
            Ok((
                node,
                Box::new(SftpContent(Arc::new(file))) as Box<dyn Content>,
            ))
        })
        .await
    }

    async fn write(&self, path: &str, offset: u64) -> Outcome<Box<dyn Writer>> {
        self.run(true, path, |session, path| async move {
            let flags = if offset == 0 {
                OpenFlags::WRITE | OpenFlags::CREATE | OpenFlags::TRUNCATE
            } else {
                let size = session.sftp.stat(path.as_str()).await?.attrs.size;
                if size.unwrap_or_default() < offset {
                    return Err(Failure::NotFound);
                }
                OpenFlags::WRITE
            };
            let opened = session.sftp.open(path, flags, FileAttributes::empty());
            let file = OpenHandle {
                handle: opened.await?.handle,
                session: session.clone(),
            };
            Ok(Box::new(SftpWriter {
                file,
                offset,
                pending: VecDeque::new(),
            }) as Box<dyn Writer>)
        })
        .await
    }

    async fn create_folder(&self, path: &str) -> Outcome<()> {
        self.run(false, path, |session, path| async move {
            session.sftp.mkdir(path, FileAttributes::empty()).await?;
            Ok(())
        })
        .await
    }

    async fn rename(&self, source: &str, target: &str, replace: bool) -> Outcome<()> {
        self.run(false, source, |session, source| async move {
            let target = self.path(&session, target);
            if !replace {
                session.sftp.rename(source, target).await?;
            } else if session.replaces {
                session.sftp.posix_rename(source, target).await?;
            } else {
                match session
                    .sftp
                    .remove(target.as_str())
                    .await
                    .map_err(Failure::from)
                {
                    Ok(_) | Err(Failure::NotFound) => {}
                    Err(error) => return Err(error),
                }
                session.sftp.rename(source, target).await?;
            }
            Ok(())
        })
        .await
    }

    async fn remove_file(&self, path: &str) -> Outcome<()> {
        self.run(false, path, |session, path| async move {
            session.sftp.remove(path).await?;
            Ok(())
        })
        .await
    }

    async fn remove_folder(&self, path: &str) -> Outcome<()> {
        self.run(false, path, |session, path| async move {
            session.sftp.rmdir(path).await?;
            Ok(())
        })
        .await
    }

    async fn free_space(&self, path: &str) -> Outcome<Option<u64>> {
        self.run(true, path, |session, path| async move {
            // An extension of OpenSSH.
            let disk = session.sftp.statvfs(path).await.ok();
            Ok(disk.map(|disk| disk.blocks_avail.saturating_mul(disk.fragment_size)))
        })
        .await
    }
}
