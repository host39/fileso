use std::ops::Range;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use async_trait::async_trait;
use bytes::{Bytes, BytesMut};
use fileso_core::ByteStream;
use futures_util::{TryStreamExt, stream};
use jiff::civil::DateTime;
use jiff::tz::TimeZone;
use suppaftp::list::{File, ListParser};
use suppaftp::tokio::{AsyncRustlsConnector, AsyncRustlsFtpStream, TokioTlsStream, TransferStream};
use suppaftp::types::FileType;
use suppaftp::{FtpError, Mode, Status};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio_rustls::TlsConnector;

use crate::destination::{Destination, below};
use crate::failure::Failure;
use crate::remote::{Content, Node, NodeKind, Outcome, Remote, Writer};
use crate::session::{CONNECT, IDLE, SILENCE, dial, within};
use crate::trust::Trust;

const BLOCK: usize = 128 * 1024;

/// A connection does one thing at a time, and is taken while a file is on the way. So each
/// operation takes an idle one or opens another.
#[derive(Clone)]
pub struct Ftp(Arc<Server>);

struct Server {
    destination: Destination,
    tls: Option<(Arc<Trust>, TlsConnector)>,
    idle: Mutex<Vec<(Session, Instant)>>,
}

struct Session {
    ftp: AsyncRustlsFtpStream,
    home: String,
    /// `MLSD` and `MLST`: exact times and sizes. Without it only the listing for people is left.
    precise: bool,
}

impl Ftp {
    /// Insists on encryption when there is `trust` to check the server with.
    pub fn new(destination: Destination, trust: Option<Arc<Trust>>) -> Outcome<Self> {
        let tls = match trust {
            None => None,
            // One configuration for all connections: servers want the TLS session of the control
            // connection again on the data connection.
            Some(trust) => {
                let connector = TlsConnector::from(Arc::new(trust.config()?));
                Some((trust, connector))
            }
        };
        Ok(Self(Arc::new(Server {
            destination,
            tls,
            idle: Mutex::new(Vec::new()),
        })))
    }

    async fn connect(&self) -> Outcome<Session> {
        within(CONNECT, self.sign_in()).await
    }

    async fn sign_in(&self) -> Outcome<Session> {
        let Destination {
            host,
            port,
            user,
            password,
            ..
        } = &self.0.destination;
        let stream = dial(host, *port).await?;
        let modern = stream.peer_addr().is_ok_and(|address| address.is_ipv6());
        let mut ftp = AsyncRustlsFtpStream::connect_with_stream(stream)
            .await
            .map_err(Failure::unreachable)?;
        if let Some((trust, connector)) = &self.0.tls {
            let connector = AsyncRustlsConnector::from(connector.clone());
            let secured = ftp.into_secure(connector, host).await;
            ftp = secured.map_err(|error| match error {
                FtpError::UnexpectedResponse(_) => Failure::NotEncrypted,
                error => trust.explain(Failure::unreachable(error)),
            })?;
        }
        let user = if user.is_empty() { "anonymous" } else { user };
        let signed_in = ftp.login(user, password).await;
        signed_in.map_err(|error| match error {
            FtpError::UnexpectedResponse(_) => Failure::SignIn,
            error => error.into(),
        })?;
        if modern {
            ftp.set_mode(Mode::ExtendedPassive);
        } else {
            // Behind a router, servers tend to name an address that only works at home.
            ftp.set_passive_nat_workaround(true);
        }
        ftp.transfer_type(FileType::Binary).await?;
        let features = ftp.feat().await.unwrap_or_default();
        let offers = |name: &str| {
            features
                .keys()
                .any(|feature| feature.eq_ignore_ascii_case(name))
        };
        let (precise, unicode) = (offers("MLST"), offers("UTF8"));
        if unicode {
            // Most servers that know it have it on already.
            let _on = ftp.opts("UTF8", Some("ON")).await;
        }
        Ok(Session {
            home: ftp.pwd().await?,
            precise,
            ftp,
        })
    }

    async fn take(&self) -> Outcome<(Session, bool)> {
        let kept = {
            let mut idle = self.idle();
            idle.retain(|(_, since)| since.elapsed() < IDLE);
            idle.pop()
        };
        match kept {
            Some((session, _)) => Ok((session, false)),
            None => Ok((self.connect().await?, true)),
        }
    }

    fn keep(&self, session: Session) {
        self.idle().push((session, Instant::now()));
    }

    fn idle(&self) -> std::sync::MutexGuard<'_, Vec<(Session, Instant)>> {
        self.0.idle.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs `work`, on a new connection when the kept one turns out to be dead and `again` tells
    /// that doing it twice does no harm. The connection comes back with the result.
    async fn hold<R, F>(
        &self,
        again: bool,
        path: &str,
        work: impl Fn(Session, String) -> F,
    ) -> Outcome<(Session, R)>
    where
        F: Future<Output = (Session, Outcome<R>)>,
    {
        loop {
            let (session, fresh) = self.take().await?;
            let path = self.path(&session, path)?;
            let worked = async { Ok(work(session, path).await) };
            let failure = match within(SILENCE, worked).await {
                Ok((session, Ok(result))) => return Ok((session, result)),
                Ok((_, Err(Failure::Lost(error)))) => Failure::Lost(error),
                Ok((session, Err(failure))) => {
                    self.keep(session);
                    return Err(failure);
                }
                Err(failure) => failure,
            };
            if fresh || !again {
                return Err(failure);
            }
        }
    }

    async fn run<R, F>(
        &self,
        again: bool,
        path: &str,
        work: impl Fn(Session, String) -> F,
    ) -> Outcome<R>
    where
        F: Future<Output = (Session, Outcome<R>)>,
    {
        let (session, result) = self.hold(again, path, work).await?;
        self.keep(session);
        Ok(result)
    }

    fn path(&self, session: &Session, path: &str) -> Outcome<String> {
        // A line break would start another command.
        if path.contains(['\r', '\n']) {
            return Err(Failure::BadName);
        }
        let folder = &self.0.destination.folder;
        let start = if folder.starts_with('/') {
            folder.clone()
        } else {
            below(&session.home, folder)
        };
        Ok(below(&start, path))
    }
}

impl From<FtpError> for Failure {
    fn from(error: FtpError) -> Self {
        let FtpError::UnexpectedResponse(response) = error else {
            return Self::lost(error);
        };
        match response.status {
            Status::NotAvailable | Status::CannotOpenDataConnection | Status::TransferAborted => {
                Self::lost(FtpError::UnexpectedResponse(response))
            }
            Status::NotLoggedIn | Status::StoringNeedAccount => Self::Denied,
            Status::RequestedActionNotTaken | Status::ExceededStorage => Self::Full,
            Status::BadFilename => Self::BadName,
            Status::BadCommand | Status::NotImplemented | Status::NotImplementedParameter => {
                Self::Unsupported
            }
            _ => Self::Refused(String::from_utf8_lossy(&response.body).trim().to_owned()),
        }
    }
}

fn node(name: &str, file: &File) -> Node {
    let kind = if file.is_directory() {
        NodeKind::Folder
    } else if file.is_symlink() {
        NodeKind::Link
    } else {
        NodeKind::File
    };
    Node {
        name: name.to_owned(),
        kind,
        size: file.size() as u64,
        modified: Some(file.modified()),
        tag: None,
    }
}

/// `None` for the folder itself, the one above, and what is not a file.
fn precise_node(line: &str) -> Option<Node> {
    let facts = line.split("; ").next()?.to_lowercase();
    if facts.contains("type=cdir") || facts.contains("type=pdir") {
        return None;
    }
    if facts.contains("type=os.unix=s") {
        let (_, name) = line.split_once("; ")?;
        return Some(Node {
            name: name.to_owned(),
            kind: NodeKind::Link,
            size: 0,
            modified: None,
            tag: None,
        });
    }
    let file = ListParser::parse_mlsd(line).ok()?;
    Some(node(file.name(), &file))
}

fn plain_node(line: &str) -> Option<Node> {
    let file = ListParser::parse_posix(line).or_else(|_| ListParser::parse_dos(line));
    let file = file.ok()?;
    Some(node(file.name(), &file))
}

async fn list(session: &mut Session, path: &str) -> Outcome<Vec<Node>> {
    // Goes there first: with a path, some servers list a missing folder as an empty one, and some
    // take a name with a space for two.
    session
        .ftp
        .cwd(path)
        .await
        .map_err(|error| match error.into() {
            Failure::Refused(_) => Failure::NotFound,
            failure => failure,
        })?;
    let nodes: Vec<_> = if session.precise {
        let lines = session.ftp.mlsd(None).await?;
        lines.iter().filter_map(|line| precise_node(line)).collect()
    } else {
        let lines = session.ftp.list(None).await?;
        lines.iter().filter_map(|line| plain_node(line)).collect()
    };
    Ok(nodes
        .into_iter()
        .filter(|node| node.name != "." && node.name != "..")
        .collect())
}

async fn stat(session: &mut Session, name: &str, path: &str) -> Outcome<Node> {
    if session.precise {
        let line = session.ftp.mlst(Some(path)).await;
        let line = line.map_err(|error| match error.into() {
            Failure::Refused(_) => Failure::NotFound,
            failure => failure,
        })?;
        let file = ListParser::parse_mlst(&line).map_err(|_| Failure::NotFound)?;
        return Ok(node(name, &file));
    }
    let folder = Node {
        name: name.to_owned(),
        kind: NodeKind::Folder,
        size: 0,
        modified: None,
        tag: None,
    };
    if name.is_empty() {
        session.ftp.cwd(path).await.map_err(|_| Failure::NotFound)?;
        return Ok(folder);
    }
    let parent = path.rsplit_once('/').map_or("", |(parent, _)| parent);
    let parent = if parent.is_empty() { "/" } else { parent };
    let nodes = list(session, parent).await?;
    let Some(found) = nodes.into_iter().find(|node| node.name == name) else {
        return hidden(session, name, path).await;
    };
    if found.kind != NodeKind::Link {
        return Ok(found);
    }
    // Nothing tells what a link leads to, but only a folder can be entered.
    if session.ftp.cwd(path).await.is_ok() {
        return Ok(folder);
    }
    let size = session.ftp.size(path).await?;
    Ok(Node {
        kind: NodeKind::File,
        size: size as u64,
        ..found
    })
}

/// A listing for people leaves out names that start with a dot.
async fn hidden(session: &mut Session, name: &str, path: &str) -> Outcome<Node> {
    let size = session
        .ftp
        .size(path)
        .await
        .map_err(|_| Failure::NotFound)?;
    let modified = session.ftp.mdtm(path).await.ok();
    // suppaftp has another version of jiff.
    let modified = modified.and_then(|time| time.to_string().parse::<DateTime>().ok());
    let modified = modified.and_then(|time| TimeZone::UTC.to_timestamp(time).ok());
    Ok(Node {
        name: name.to_owned(),
        kind: NodeKind::File,
        size: size as u64,
        modified: modified.map(|time| time.into()),
        tag: None,
    })
}

async fn rename(session: &mut Session, source: &str, target: &str, replace: bool) -> Outcome<()> {
    match session
        .ftp
        .rename(source, target)
        .await
        .map_err(Failure::from)
    {
        Err(Failure::Refused(_)) if replace => {
            session.ftp.rm(target).await?;
            Ok(session.ftp.rename(source, target).await?)
        }
        result => result,
    }
}

/// The data connection of one file. suppaftp keeps the name of its type to itself.
#[async_trait]
trait Transfer: AsyncRead + AsyncWrite + Send + Unpin {
    /// Waits until the server confirms the file.
    async fn end(self: Box<Self>) -> Outcome<()>;
}

#[async_trait]
impl<T: TokioTlsStream + Send + Unpin> Transfer for TransferStream<T> {
    async fn end(self: Box<Self>) -> Outcome<()> {
        within(SILENCE, async { Ok(self.finish().await?) }).await
    }
}

async fn retrieve(session: &mut Session, path: &str, start: u64) -> Outcome<Box<dyn Transfer>> {
    let start = usize::try_from(start).map_err(Failure::lost)?;
    session.ftp.resume_transfer(start).await?;
    Ok(Box::new(session.ftp.retr_as_stream(path).await?))
}

struct FtpContent {
    server: Ftp,
    path: String,
    size: u64,
}

impl Content for FtpContent {
    fn read(self: Box<Self>, range: Range<u64>) -> ByteStream {
        let whole = range.end == self.size;
        let opened = async move {
            let started = self
                .server
                .hold(true, &self.path, |mut session, path| async move {
                    let transfer = retrieve(&mut session, &path, range.start).await;
                    (session, transfer)
                });
            let (session, transfer) = started.await.map_err(std::io::Error::other)?;
            let state = Reading {
                transfer,
                session,
                left: range.end - range.start,
                whole,
                server: self.server,
            };
            Ok::<_, std::io::Error>(stream::try_unfold(state, Reading::next))
        };
        Box::pin(stream::once(opened).try_flatten())
    }
}

struct Reading {
    server: Ftp,
    session: Session,
    transfer: Box<dyn Transfer>,
    left: u64,
    whole: bool,
}

impl Reading {
    async fn next(mut self) -> std::io::Result<Option<(Bytes, Self)>> {
        if self.left == 0 {
            // Stopping in the middle leaves a connection that is not worth keeping.
            if self.whole && self.transfer.end().await.is_ok() {
                self.server.keep(self.session);
            }
            return Ok(None);
        }
        let most = usize::try_from(self.left).unwrap_or(BLOCK).min(BLOCK);
        let mut block = BytesMut::with_capacity(most);
        let mut limited = (&mut self.transfer).take(most as u64);
        let read = tokio::time::timeout(SILENCE, limited.read_buf(&mut block)).await??;
        if read == 0 {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        self.left -= read as u64;
        Ok(Some((block.freeze(), self)))
    }
}

struct FtpWriter {
    server: Ftp,
    session: Session,
    path: String,
    /// The server confirms a file only when its transfer ends, so every [`Writer::sync`] ends it.
    transfer: Option<Box<dyn Transfer>>,
}

#[async_trait]
impl Writer for FtpWriter {
    async fn write(&mut self, bytes: Bytes) -> Outcome<()> {
        let transfer = match &mut self.transfer {
            Some(transfer) => transfer,
            none => {
                let appended = async { Ok(self.session.ftp.append_with_stream(&self.path).await?) };
                none.insert(Box::new(within(SILENCE, appended).await?))
            }
        };
        let written = async { transfer.write_all(&bytes).await.map_err(Failure::lost) };
        within(SILENCE, written).await
    }

    async fn sync(&mut self) -> Outcome<()> {
        match self.transfer.take() {
            Some(transfer) => transfer.end().await,
            None => Ok(()),
        }
    }

    async fn finish(mut self: Box<Self>) -> Outcome<()> {
        self.sync().await?;
        self.server.keep(self.session);
        Ok(())
    }
}

#[async_trait]
impl Remote for Ftp {
    async fn stat(&self, path: &str) -> Outcome<Node> {
        let name = path.rsplit('/').next().unwrap_or_default();
        self.run(true, path, |mut session, path| async move {
            let node = stat(&mut session, name, &path).await;
            (session, node)
        })
        .await
    }

    async fn list(&self, path: &str) -> Outcome<Vec<Node>> {
        self.run(true, path, |mut session, path| async move {
            let nodes = list(&mut session, &path).await;
            (session, nodes)
        })
        .await
    }

    async fn open(&self, path: &str) -> Outcome<(Node, Box<dyn Content>)> {
        let node = self.stat(path).await?;
        if node.kind != NodeKind::File {
            return Err(Failure::WrongKind("file"));
        }
        let content = FtpContent {
            server: self.clone(),
            path: path.to_owned(),
            size: node.size,
        };
        Ok((node, Box::new(content)))
    }

    async fn write(&self, path: &str, offset: u64) -> Outcome<Box<dyn Writer>> {
        let (mut session, _) = self.take().await?;
        let full = self.path(&session, path)?;
        let name = path.rsplit('/').next().unwrap_or_default();
        let opened = async {
            if offset == 0 {
                return Ok(session.ftp.put_with_stream(&full).await?);
            }
            let size = stat(&mut session, name, &full).await?.size;
            if size < offset {
                return Err(Failure::NotFound);
            }
            if size == offset {
                return Ok(session.ftp.append_with_stream(&full).await?);
            }
            let start = usize::try_from(offset).map_err(Failure::lost)?;
            session.ftp.resume_transfer(start).await?;
            Ok(session.ftp.put_with_stream(&full).await?)
        };
        let transfer = within(SILENCE, opened).await?;
        Ok(Box::new(FtpWriter {
            server: self.clone(),
            session,
            path: full,
            transfer: Some(Box::new(transfer)),
        }))
    }

    async fn create_folder(&self, path: &str) -> Outcome<()> {
        self.run(false, path, |mut session, path| async move {
            let done = session.ftp.mkdir(path).await.map_err(Failure::from);
            (session, done)
        })
        .await
    }

    /// Servers replace a file at `target`, or refuse to. Then the file has to go first.
    async fn rename(&self, source: &str, target: &str, replace: bool) -> Outcome<()> {
        self.run(false, source, |mut session, source| async move {
            let renamed = match self.path(&session, target) {
                Ok(target) => rename(&mut session, &source, &target, replace).await,
                Err(failure) => Err(failure),
            };
            (session, renamed)
        })
        .await
    }

    async fn remove_file(&self, path: &str) -> Outcome<()> {
        self.run(false, path, |mut session, path| async move {
            let done = session.ftp.rm(path).await.map_err(Failure::from);
            (session, done)
        })
        .await
    }

    async fn remove_folder(&self, path: &str) -> Outcome<()> {
        self.run(false, path, |mut session, path| async move {
            let done = session.ftp.rmdir(path).await.map_err(Failure::from);
            (session, done)
        })
        .await
    }
}
