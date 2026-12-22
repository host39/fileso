//! The servers a person added, each one as a device with its files.

use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use axum::body::Body;
use axum::http::{Request, Response, Uri};
use axum::{Extension, Router};
use fileso_contracts::{ConnectionDto, ConnectionKind, ConnectionRequest};
use fileso_core::{
    Access, Caller, DomainError, DomainResult, EntryKind, EntryPath, FileService, FileStore, Place,
    Share, ShareName, UploadService,
};
use fileso_middleware::FileCaller;
use fileso_remote::{
    Destination, Failure, HttpClient, Protocol, RemoteStore, Trust, WebAddress, connect, roots,
};
use fileso_routes::{FilesState, quick, transfers};
use fileso_storage::UploadFiles;
use rustls::RootCertStore;
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, OnceCell};
use tower::ServiceExt;
use uuid::Uuid;

use crate::gateway::Gateway;
use crate::saved::Saved;
use crate::vault::Vault;

/// The one share of a server that is not a Fileso.
const SHARE: &str = "files";
const LONGEST_NAME: usize = 64;

#[derive(Clone, Deserialize, Serialize)]
struct Record {
    id: Uuid,
    kind: ConnectionKind,
    name: String,
    address: String,
    port: Option<u16>,
    folder: String,
    user: String,
    encrypted: bool,
    saves_password: bool,
    fingerprint: Option<String>,
    /// Otherwise nobody has to sign in.
    needs_password: bool,
    /// Sealed by the [`Vault`].
    password: Option<String>,
}

#[derive(Clone)]
struct Connection {
    record: Record,
    password: Option<String>,
    service: Service,
}

#[derive(Clone)]
enum Service {
    Files(Router, Arc<UploadService>),
    Fileso(Box<Gateway>),
    /// The password is missing.
    Locked,
}

pub struct Connections {
    vault: Arc<dyn Vault>,
    saved: Saved,
    /// For unfinished uploads, one folder each.
    state: PathBuf,
    api: Arc<str>,
    roots: OnceCell<Arc<RootCertStore>>,
    all: RwLock<Vec<Connection>>,
    /// Held while something changes.
    changing: Mutex<()>,
}

/// What went wrong with a server as a whole.
pub fn about(failure: Failure) -> DomainError {
    let share = ShareName::parse(SHARE);
    share.map_or_else(
        |error| error,
        |share| failure.about(&Place::new(share, EntryPath::root())),
    )
}

impl Connections {
    pub async fn load(state: PathBuf, api: Arc<str>, vault: Arc<dyn Vault>) -> Self {
        let connections = Self {
            vault,
            saved: Saved::new(state.join("connections.json")),
            state,
            api,
            roots: OnceCell::new(),
            all: RwLock::default(),
            changing: Mutex::default(),
        };
        let records: Vec<Record> = connections.saved.load().await;
        for record in records {
            let password = match &record.password {
                None => None,
                // For example restored on another phone. The person can type it again.
                Some(sealed) => connections.vault.open(sealed).await.ok(),
            };
            let service = connections.serve(&record, password.as_deref()).await;
            let service = service.unwrap_or_else(|error| {
                tracing::error!(error = %error, "phone.connections.load.failed");
                Service::Locked
            });
            connections.put(Connection {
                record,
                password,
                service,
            });
        }
        connections
    }

    pub fn list(&self) -> Vec<ConnectionDto> {
        self.read().iter().map(Connection::dto).collect()
    }

    pub async fn add(&self, request: ConnectionRequest) -> DomainResult<ConnectionDto> {
        let _changing = self.changing.lock().await;
        self.save(Uuid::new_v4(), request, None).await
    }

    pub async fn change(
        &self,
        id: &str,
        request: ConnectionRequest,
    ) -> DomainResult<ConnectionDto> {
        let _changing = self.changing.lock().await;
        let current = self.find(id)?;
        self.save(current.record.id, request, Some(current)).await
    }

    /// Takes the password of a connection that lacks it.
    pub async fn unlock(&self, id: &str, password: String) -> DomainResult<ConnectionDto> {
        let _changing = self.changing.lock().await;
        let record = self.find(id)?.record;
        self.accept(record, Some(password)).await
    }

    pub async fn remove(&self, id: &str) -> DomainResult<()> {
        let _changing = self.changing.lock().await;
        let id = self.find(id)?.record.id;
        self.write().retain(|connection| connection.record.id != id);
        self.store().await?;
        match tokio::fs::remove_dir_all(self.uploads(id)).await {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                tracing::warn!(error = %error, "phone.connections.cleanup.failed");
            }
            _ => {}
        }
        Ok(())
    }

    /// Answers a request below `/devices/{device}`. `device` is a connection, or a device of the
    /// Fileso server behind it after a dot. `original` is the address before any nesting.
    pub async fn forward(
        &self,
        device: &str,
        original: Uri,
        mut request: Request<Body>,
    ) -> DomainResult<Response<Body>> {
        let (id, inner) = match device.split_once('.') {
            Some((id, inner)) => (id, Some(inner)),
            None => (device, None),
        };
        match self.find(id)?.service {
            Service::Files(router, _) if inner.is_none() => {
                *request.uri_mut() = original;
                // Among them the parameters of the outer path, which would mix with the inner ones.
                request.extensions_mut().clear();
                router
                    .oneshot(request)
                    .await
                    .map_err(|never| match never {})
            }
            Service::Files(..) => Err(DomainError::not_found("Device", device)),
            Service::Fileso(gateway) => {
                let own = format!("{}/devices/{device}", self.api);
                let path = original.path_and_query().map_or("", |path| path.as_str());
                let path = path.strip_prefix(&own).unwrap_or_default();
                let path = match inner {
                    Some(inner) => format!("/api/devices/{inner}{path}"),
                    None => format!("/api{path}"),
                };
                gateway.forward(&path, request).await.map_err(about)
            }
            Service::Locked => Err(DomainError::business_rule(
                "Enter the password of this connection first.",
                "CONNECTION_LOCKED",
            )),
        }
    }

    /// The Fileso server `id`, how to trust it, and the way to it.
    pub async fn fileso(&self, id: &str) -> DomainResult<(String, rustls::ClientConfig, Gateway)> {
        let Connection {
            record, service, ..
        } = self.find(id)?;
        match service {
            Service::Fileso(gateway) => {
                let trust = Trust::new(record.fingerprint, self.roots().await);
                Ok((record.address, trust.config().map_err(about)?, *gateway))
            }
            _ => Err(DomainError::validation("Choose a Fileso server.").with_field("connection")),
        }
    }

    /// Deletes what is left of uploads nobody went on with.
    pub async fn purge(&self) {
        let services: Vec<_> = self
            .read()
            .iter()
            .map(|found| found.service.clone())
            .collect();
        for service in services {
            if let Service::Files(_, uploads) = service
                && let Err(error) = uploads.purge().await
            {
                tracing::warn!(error = %error, "phone.connections.purge.failed");
            }
        }
    }

    async fn save(
        &self,
        id: Uuid,
        request: ConnectionRequest,
        current: Option<Connection>,
    ) -> DomainResult<ConnectionDto> {
        let mut record = record(id, &request)?;
        let mut password = request.password.filter(|password| !password.is_empty());
        if let Some(Connection {
            record: known,
            password: kept,
            ..
        }) = current
        {
            let same_server = (known.kind, &known.address, known.port)
                == (record.kind, &record.address, record.port);
            if same_server {
                record.fingerprint = record.fingerprint.or(known.fingerprint);
                password = password.or(kept);
            }
        }
        record.needs_password = record.kind == ConnectionKind::Fileso || password.is_some();
        self.accept(record, password).await
    }

    /// Saves the connection once the server let it in.
    async fn accept(
        &self,
        mut record: Record,
        password: Option<String>,
    ) -> DomainResult<ConnectionDto> {
        self.check(&record, password.as_deref()).await?;
        record.password = match &password {
            Some(password) if record.saves_password => Some(self.vault.seal(password).await?),
            _ => None,
        };
        let connection = Connection {
            service: self.serve(&record, password.as_deref()).await?,
            record,
            password,
        };
        let dto = connection.dto();
        self.put(connection);
        self.store().await?;
        Ok(dto)
    }

    async fn check(&self, record: &Record, password: Option<&str>) -> DomainResult<()> {
        if record.kind == ConnectionKind::Fileso {
            return self.gateway(record, password).await?.check().await;
        }
        let (store, share) = self.files(record, password).await?;
        let root = store.entry(&Place::new(share, EntryPath::root())).await?;
        if root.kind == EntryKind::Folder {
            Ok(())
        } else {
            Err(about(Failure::NotFound))
        }
    }

    async fn serve(&self, record: &Record, password: Option<&str>) -> DomainResult<Service> {
        if record.kind == ConnectionKind::Fileso {
            // Without a token too: someone has to be able to sign in.
            return Ok(Service::Fileso(Box::new(
                self.gateway(record, password).await?,
            )));
        }
        if record.needs_password && password.is_none() {
            return Ok(Service::Locked);
        }
        let (store, name) = self.files(record, password).await?;
        let store = Arc::new(store);
        let share = Share {
            name,
            access: Access::ReadWrite,
            networks: Vec::new(),
        };
        let state = self.uploads(record.id);
        tokio::fs::create_dir_all(&state)
            .await
            .map_err(|error| DomainError::internal("phone.connections.state.failed", error))?;
        let files = Arc::new(FileService::new(vec![share], store.clone()));
        let repository = Arc::new(UploadFiles::new(state));
        let uploads = Arc::new(UploadService::new(files.clone(), store, repository));
        let api: Arc<str> = format!("{}/devices/{}", self.api, record.id).into();
        let state = FilesState {
            files,
            uploads: uploads.clone(),
            dav: api.clone(),
            api: api.clone(),
        };
        let (routes, _) = quick().merge(transfers()).split_for_parts();
        let router = Router::new()
            .nest(&api, routes.with_state(state))
            .layer(Extension(FileCaller(Caller::Owner)));
        Ok(Service::Files(router, uploads))
    }

    async fn files(
        &self,
        record: &Record,
        password: Option<&str>,
    ) -> DomainResult<(RemoteStore, ShareName)> {
        let destination = destination(record, password)?;
        let remote = connect(destination, self.roots().await).map_err(about)?;
        Ok((RemoteStore::new(remote), ShareName::parse(SHARE)?))
    }

    async fn gateway(&self, record: &Record, token: Option<&str>) -> DomainResult<Gateway> {
        let trust = Trust::new(record.fingerprint.clone(), self.roots().await);
        let client = HttpClient::new(trust).map_err(about)?;
        Gateway::new(client, web_address(&record.address)?, token)
    }

    /// Reading them takes a moment that only the first connection costs.
    async fn roots(&self) -> Arc<RootCertStore> {
        let read = async || {
            let read = tokio::task::spawn_blocking(roots).await;
            read.unwrap_or_else(|_| Arc::new(RootCertStore::empty()))
        };
        self.roots.get_or_init(read).await.clone()
    }

    fn uploads(&self, id: Uuid) -> PathBuf {
        self.state.join(format!("uploads-{id}"))
    }

    fn find(&self, id: &str) -> DomainResult<Connection> {
        let id: Option<Uuid> = id.parse().ok();
        let all = self.read();
        let found = all
            .iter()
            .find(|connection| Some(connection.record.id) == id);
        found
            .cloned()
            .ok_or_else(|| DomainError::not_found("Connection", id.unwrap_or_default()))
    }

    fn put(&self, connection: Connection) {
        let mut all = self.write();
        let id = connection.record.id;
        match all.iter_mut().find(|known| known.record.id == id) {
            Some(known) => *known = connection,
            None => all.push(connection),
        }
    }

    async fn store(&self) -> DomainResult<()> {
        let records: Vec<_> = self
            .read()
            .iter()
            .map(|found| found.record.clone())
            .collect();
        self.saved.store(&records).await
    }

    fn read(&self) -> std::sync::RwLockReadGuard<'_, Vec<Connection>> {
        self.all
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn write(&self) -> std::sync::RwLockWriteGuard<'_, Vec<Connection>> {
        self.all
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl Connection {
    fn dto(&self) -> ConnectionDto {
        let record = &self.record;
        ConnectionDto {
            id: record.id.to_string(),
            kind: record.kind,
            name: record.name.clone(),
            address: record.address.clone(),
            port: record.port,
            folder: record.folder.clone(),
            user: record.user.clone(),
            encrypted: record.encrypted,
            saves_password: record.saves_password,
            locked: record.needs_password && self.password.is_none(),
        }
    }
}

fn record(id: Uuid, request: &ConnectionRequest) -> DomainResult<Record> {
    let name = request.name.trim();
    if name.is_empty() || name.chars().count() > LONGEST_NAME {
        return Err(
            DomainError::validation("Give it a name of up to 64 characters.").with_field("name"),
        );
    }
    let address = request.address.trim();
    let is_fileso = request.kind == ConnectionKind::Fileso;
    let is_web = is_fileso || request.kind == ConnectionKind::Webdav;
    let address = if is_web {
        let web = web_address(address)?;
        if is_fileso && !web.path().is_empty() {
            return Err(
                DomainError::validation("Leave out what comes after the host.")
                    .with_field("address"),
            );
        }
        web.to_string()
    } else {
        host(address)?.to_owned()
    };
    let folder = request.folder.trim();
    if request.kind == ConnectionKind::Smb && folder.trim_matches('/').is_empty() {
        return Err(DomainError::validation("Name the share.").with_field("folder"));
    }
    // `..` would lead out of the folder a person means to stay in.
    EntryPath::parse(folder.trim_matches('/'))
        .map_err(|_| DomainError::validation("This is not a folder.").with_field("folder"))?;
    Ok(Record {
        id,
        kind: request.kind,
        name: name.to_owned(),
        address,
        port: request.port.filter(|_| !is_web),
        folder: folder.to_owned(),
        user: request.user.trim().to_owned(),
        encrypted: request.encrypted,
        saves_password: request.saves_password,
        fingerprint: request.fingerprint.clone(),
        needs_password: false,
        password: None,
    })
}

/// A name or an IP address.
fn host(text: &str) -> DomainResult<&str> {
    let bare = text.trim_start_matches('[').trim_end_matches(']');
    let valid = !bare.is_empty()
        && bare
            .chars()
            .all(|symbol| symbol.is_alphanumeric() || "-._:%".contains(symbol))
        && (!bare.contains(':') || bare.split('%').next().is_some_and(is_ipv6));
    if valid {
        Ok(bare)
    } else {
        Err(DomainError::validation("Enter a host name or an IP address.").with_field("address"))
    }
}

fn is_ipv6(text: &str) -> bool {
    text.parse::<std::net::Ipv6Addr>().is_ok()
}

fn web_address(text: &str) -> DomainResult<WebAddress> {
    WebAddress::parse(text).ok_or_else(|| {
        DomainError::validation("Enter an address that starts with https:// or http://.")
            .with_field("address")
    })
}

fn destination(record: &Record, password: Option<&str>) -> DomainResult<Destination> {
    let mut folder = record.folder.clone();
    let mut host = record.address.clone();
    let (protocol, port) = match record.kind {
        ConnectionKind::Smb => {
            let path = folder.trim_matches('/').to_owned();
            let (share, rest) = path.split_once('/').unwrap_or((&path, ""));
            folder = rest.to_owned();
            let share = share.to_owned();
            (Protocol::Smb { share }, 445)
        }
        ConnectionKind::Sftp => (Protocol::Sftp, 22),
        ConnectionKind::Ftp => {
            let encrypted = record.encrypted;
            (Protocol::Ftp { encrypted }, 21)
        }
        ConnectionKind::Webdav | ConnectionKind::Fileso => {
            let address = web_address(&record.address)?;
            address.host().clone_into(&mut host);
            (Protocol::WebDav { address }, 443)
        }
    };
    Ok(Destination {
        protocol,
        host,
        port: record.port.unwrap_or(port),
        folder,
        user: record.user.clone(),
        password: password.unwrap_or_default().to_owned(),
        fingerprint: record.fingerprint.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_hosts() {
        for (text, expected) in [
            ("nas.local", Some("nas.local")),
            ("192.168.1.20", Some("192.168.1.20")),
            ("[fd00::2]", Some("fd00::2")),
            ("nas:445", None),
            ("smb://nas", None),
            ("nas/share", None),
            ("", None),
        ] {
            assert_eq!(host(text).ok(), expected, "{text}");
        }
    }
}
