//! What the app on a phone runs: the routes of the server, for the files of the phone itself.
//!
//! The app's screens are a web page, and a page can only fetch files over HTTP. So this listens on
//! the loopback interface, on a random port. Other apps on the phone can reach that port too,
//! which is why every address starts with a random secret that only the page learns.
//!
//! Nothing here needs a network, an account or a server.

mod library;
mod routes;
mod scan;

use std::collections::BTreeMap;
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use fileso_core::{
    Access, DomainError, DomainResult, FileService, Share, ShareName, UploadService,
};
use fileso_middleware::{CorsOptions, cors};
use fileso_routes::FilesState;
use fileso_storage::{LocalStore, UploadFiles};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

use crate::library::Library;
use crate::routes::PhoneState;

/// The main storage or a memory card.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Storage {
    pub share: ShareName,
    pub name: String,
    pub path: PathBuf,
    pub removable: bool,
}

/// Serves until it is dropped.
pub struct Phone {
    address: String,
    storages: Vec<Storage>,
    server: JoinHandle<()>,
}

impl Phone {
    /// `state` is a folder of the app for unfinished uploads. `origin` is where the page is from.
    pub async fn start(storages: Vec<Storage>, state: PathBuf, origin: &str) -> DomainResult<Self> {
        let failed = |error| DomainError::internal("phone.start.failed", error);
        tokio::fs::create_dir_all(&state).await.map_err(failed)?;
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .map_err(failed)?;
        let port = listener.local_addr().map_err(failed)?.port();
        let secret = secret()?;
        let router = router(&storages, state, &secret, origin);
        let server = tokio::spawn(async move {
            if let Err(error) = axum::serve(listener, router).await {
                tracing::error!(error = %error, "phone.server.failed");
            }
        });
        Ok(Self {
            address: format!("http://127.0.0.1:{port}/{secret}"),
            storages,
            server,
        })
    }

    /// The routes are below this. Whoever knows it can use the files, so it is never logged.
    pub fn address(&self) -> &str {
        &self.address
    }

    pub fn storages(&self) -> &[Storage] {
        &self.storages
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        self.server.abort();
    }
}

fn secret() -> DomainResult<String> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes)
        .map_err(|error| DomainError::internal("phone.secret.failed", error))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn router(storages: &[Storage], state: PathBuf, secret: &str, origin: &str) -> Router {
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
        Arc::new(UploadFiles::new(state)),
    ));
    let api: Arc<str> = format!("/{secret}/api").into();
    let state = PhoneState {
        library: Arc::new(Library::new(storages.to_vec(), files.clone())),
        files: FilesState {
            files,
            uploads,
            dav: api.clone(),
            api,
        },
    };
    routes::router(state).layer(cors(CorsOptions {
        allow_localhost: false,
        allowed_origins: vec![origin.to_owned()],
    }))
}

#[cfg(test)]
mod tests;
