//! What the app on a phone runs: the routes of the server, for the files of the phone itself.
//!
//! The app's screens are a web page, and a page can only fetch files over HTTP. So this listens on
//! the loopback interface, on a random port. Other apps on the phone can reach that port too,
//! which is why every address starts with a random secret that only the page learns.
//!
//! The files of the phone need no network, account or server. Other servers a person adds, and the
//! devices behind them, are below `/devices/{id}` with the same routes (ADR-014).

mod connections;
mod gateway;
mod library;
mod routes;
mod saved;
mod scan;
mod sharing;
mod transfers;
mod vault;

use std::collections::BTreeMap;
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use fileso_core::{
    Access, DomainError, DomainResult, FileService, Share, ShareName, UploadService,
};
use fileso_middleware::{CorsOptions, cors};
use fileso_routes::FilesState;
use fileso_storage::{LocalStore, UploadFiles};
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::connections::Connections;
use crate::library::Library;
use crate::routes::Managed;
use crate::saved::Saved;
use crate::sharing::SharingService;
pub use crate::transfers::Activity;
use crate::transfers::{Client, Queue};
pub use crate::vault::Vault;

const PURGE_INTERVAL: Duration = Duration::from_secs(60 * 60);
const REPORT_INTERVAL: Duration = Duration::from_secs(1);

/// The main storage or a memory card.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Storage {
    pub share: ShareName,
    pub name: String,
    pub path: PathBuf,
    pub removable: bool,
}

/// Serves, copies and shares until it is dropped.
pub struct Phone {
    address: String,
    storages: Vec<Storage>,
    services: Services,
    tasks: Vec<JoinHandle<()>>,
}

impl Phone {
    /// `state` is a folder of the app for its settings and unfinished uploads. `origin` is where
    /// the page is from.
    pub async fn start(
        storages: Vec<Storage>,
        state: PathBuf,
        vault: Arc<dyn Vault>,
        origin: &str,
    ) -> DomainResult<Self> {
        let failed = |error| DomainError::internal("phone.start.failed", error);
        tokio::fs::create_dir_all(&state).await.map_err(failed)?;
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .map_err(failed)?;
        let port = listener.local_addr().map_err(failed)?.port();
        let secret = secret()?;
        let (router, services) = assemble(&storages, state, vault, &secret, origin).await;
        let server = tokio::spawn(async move {
            if let Err(error) = axum::serve(listener, router).await {
                tracing::error!(error = %error, "phone.server.failed");
            }
        });
        let tasks = vec![
            server,
            tokio::spawn(services.clone().purge()),
            tokio::spawn(services.clone().report()),
        ];
        Ok(Self {
            address: format!("http://127.0.0.1:{port}/{secret}"),
            storages,
            services,
            tasks,
        })
    }

    /// The routes are below this. Whoever knows it can use the files, so it is never logged.
    pub fn address(&self) -> &str {
        &self.address
    }

    pub fn storages(&self) -> &[Storage] {
        &self.storages
    }

    /// Android only leaves the app running in the background while it says what it does.
    pub fn activity(&self) -> watch::Receiver<Activity> {
        self.services.transfers.activity()
    }

    /// Whether other devices can reach the phone.
    pub fn sharing(&self) -> watch::Receiver<bool> {
        self.services.sharing.active()
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        for task in &self.tasks {
            task.abort();
        }
        self.services.transfers.halt();
        self.services.sharing.halt();
    }
}

#[derive(Clone)]
struct Services {
    uploads: Arc<UploadService>,
    connections: Arc<Connections>,
    transfers: Arc<Queue>,
    sharing: Arc<SharingService>,
}

impl Services {
    async fn purge(self) {
        let mut hourly = tokio::time::interval(PURGE_INTERVAL);
        loop {
            hourly.tick().await;
            if let Err(error) = self.uploads.purge().await {
                tracing::warn!(error = %error, "phone.purge.failed");
            }
            self.connections.purge().await;
        }
    }

    async fn report(self) {
        let mut often = tokio::time::interval(REPORT_INTERVAL);
        loop {
            often.tick().await;
            self.transfers.report();
        }
    }
}

fn secret() -> DomainResult<String> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes)
        .map_err(|error| DomainError::internal("phone.secret.failed", error))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

async fn assemble(
    storages: &[Storage],
    state: PathBuf,
    vault: Arc<dyn Vault>,
    secret: &str,
    origin: &str,
) -> (Router, Services) {
    let folders: BTreeMap<_, _> = storages
        .iter()
        .map(|storage| (storage.share.clone(), storage.path.clone()))
        .collect();
    let shares = storages
        .iter()
        .map(|storage| Share {
            name: storage.share.clone(),
            access: Access::ReadWrite,
            networks: Vec::new(),
        })
        .collect();
    let store = Arc::new(LocalStore::new(folders));
    let files = Arc::new(FileService::new(shares, store.clone()));
    let uploads = Arc::new(UploadService::new(
        files.clone(),
        store,
        Arc::new(UploadFiles::new(state.clone())),
    ));
    let api: Arc<str> = format!("/{secret}/api").into();
    let connections = Connections::load(state.clone(), api.clone(), vault.clone()).await;
    let connections = Arc::new(connections);
    let library = Arc::new(Library::new(storages.to_vec(), files.clone()));
    let served = FilesState {
        files,
        uploads: uploads.clone(),
        dav: api.clone(),
        api: api.clone(),
    };
    let router = routes::files(served, library, connections.clone());
    let client = Client::new(router.clone(), &api);
    let transfers = Queue::load(client, Saved::new(state.join("transfers.json"))).await;
    let sharing = SharingService::load(state, storages.to_vec(), connections.clone(), vault).await;
    let sharing = Arc::new(sharing);
    let managed = Managed {
        connections: connections.clone(),
        transfers: transfers.clone(),
        sharing: sharing.clone(),
    };
    let router = router
        .merge(routes::managed(&api, managed))
        .layer(cors(CorsOptions {
            allow_localhost: false,
            allowed_origins: vec![origin.to_owned()],
        }));
    let services = Services {
        uploads,
        connections,
        transfers,
        sharing,
    };
    (router, services)
}

#[cfg(test)]
mod tests;
