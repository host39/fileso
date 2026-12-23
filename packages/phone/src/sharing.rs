//! Folders of the phone that the owner's other devices can open, through a Fileso server.

use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use axum::http::Method;
use fileso_contracts::{
    DetailsResponse, DeviceKind, RegisterDeviceRequest, RegisteredDevice, ShareAccess,
    SharedFolder, Sharing, SharingStatus,
};
use fileso_core::{
    Access, DeviceKey, DomainError, DomainResult, EntryPath, FileService, Share, ShareName,
    UploadService,
};
use fileso_storage::{LocalStore, UploadFiles};
use fileso_tunnel::agent::{Agent, Server};
use serde::{Deserialize, Serialize};
use tokio::sync::{Mutex, watch};
use tokio::task::JoinHandle;

use crate::Storage;
use crate::connections::Connections;
use crate::saved::Saved;
use crate::vault::Vault;

const LONGEST_SHARE: usize = 40;

#[derive(Clone, Default, Deserialize, Serialize)]
struct Stored {
    sharing: Option<Sharing>,
    registration: Option<Registration>,
}

/// How a server knows this phone.
#[derive(Clone, Deserialize, Serialize)]
struct Registration {
    connection: String,
    /// Of the server, the only one that may see the key.
    address: String,
    /// The name it was registered with.
    name: String,
    device: String,
    /// Sealed by the [`Vault`].
    key: String,
}

pub struct SharingService {
    vault: Arc<dyn Vault>,
    connections: Arc<Connections>,
    storages: Vec<Storage>,
    /// For unfinished uploads.
    uploads: PathBuf,
    saved: Saved,
    current: Mutex<Stored>,
    /// Runs while folders are shared.
    agent: std::sync::Mutex<Option<JoinHandle<()>>>,
    active: watch::Sender<bool>,
}

impl SharingService {
    pub async fn load(
        state: PathBuf,
        storages: Vec<Storage>,
        connections: Arc<Connections>,
        vault: Arc<dyn Vault>,
    ) -> Self {
        let saved = Saved::new(state.join("sharing.json"));
        let service = Self {
            vault,
            connections,
            storages,
            uploads: state.join("uploads-shared"),
            current: Mutex::new(saved.load().await),
            saved,
            agent: std::sync::Mutex::default(),
            active: watch::Sender::default(),
        };
        service.run(&*service.current.lock().await).await;
        service
    }

    /// Whether other devices can reach the phone now.
    pub fn active(&self) -> watch::Receiver<bool> {
        self.active.subscribe()
    }

    pub async fn status(&self) -> SharingStatus {
        status(&*self.current.lock().await)
    }

    pub async fn change(&self, sharing: Sharing) -> DomainResult<SharingStatus> {
        let mut current = self.current.lock().await;
        if sharing.name.trim().is_empty() {
            return Err(DomainError::validation("Give the phone a name.").with_field("name"));
        }
        self.shares(&sharing.folders)?;
        let mut next = Stored {
            sharing: Some(sharing.clone()),
            registration: current.registration.clone(),
        };
        if sharing.enabled {
            let connection = sharing.connection.clone().ok_or_else(|| {
                DomainError::validation("Choose a Fileso server.").with_field("connection")
            })?;
            let fits = current.registration.as_ref().is_some_and(|known| {
                known.connection == connection && known.name == sharing.name.trim()
            });
            if !fits {
                let registration = self.register(connection, sharing.name.trim()).await?;
                next.registration = Some(registration);
                self.deregister(current.registration.as_ref()).await;
            }
        }
        *current = next;
        self.saved.store(&*current).await?;
        self.run(&current).await;
        Ok(status(&current))
    }

    /// Call it before a connection goes away.
    pub async fn forget(&self, connection: &str) -> DomainResult<()> {
        let mut current = self.current.lock().await;
        let registration = current
            .registration
            .take_if(|known| known.connection == connection);
        self.deregister(registration.as_ref()).await;
        if let Some(sharing) = &mut current.sharing
            && sharing.connection.as_deref() == Some(connection)
        {
            sharing.enabled = false;
            sharing.connection = None;
        }
        self.saved.store(&*current).await?;
        self.run(&current).await;
        Ok(())
    }

    /// Connects again, after the way to the server changed. Sharing ends when it is another server,
    /// which does not know this phone.
    pub async fn restart(&self) -> DomainResult<()> {
        let mut current = self.current.lock().await;
        if let Some(known) = &current.registration {
            let server = self.connections.fileso(&known.connection).await;
            if !server.is_ok_and(|(address, ..)| address == known.address) {
                current.registration = None;
                if let Some(sharing) = &mut current.sharing {
                    sharing.enabled = false;
                }
                self.saved.store(&*current).await?;
            }
        }
        self.run(&current).await;
        Ok(())
    }

    pub fn halt(&self) {
        let mut agent = self
            .agent
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(agent) = agent.take() {
            agent.abort();
        }
    }

    async fn run(&self, current: &Stored) {
        self.halt();
        let agent = match self.agent(current).await {
            Ok(agent) => agent,
            Err(error) => {
                tracing::error!(error = %error, "phone.sharing.start.failed");
                None
            }
        };
        self.active.send_replace(agent.is_some());
        let mut running = self
            .agent
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *running = agent.map(|agent| {
            tokio::spawn(async move {
                if let Err(error) = agent.uploads.purge().await {
                    tracing::warn!(error = %error, "phone.sharing.purge.failed");
                }
                agent.run().await;
            })
        });
    }

    async fn agent(&self, current: &Stored) -> DomainResult<Option<Agent>> {
        let (Some(sharing), Some(registration)) = (&current.sharing, &current.registration) else {
            return Ok(None);
        };
        if !sharing.enabled {
            return Ok(None);
        }
        let (address, tls, _) = self.connections.fileso(&registration.connection).await?;
        let key = self.vault.open(&registration.key).await?;
        let key = DeviceKey::parse(&key).ok_or_else(|| {
            DomainError::business_rule("The key of this phone is damaged.", "INVALID_DEVICE_KEY")
        })?;
        let server = Server::parse(&address)
            .map_err(|error| DomainError::internal("phone.sharing.server.invalid", error))?;
        let shares = self.shares(&sharing.folders)?;
        tokio::fs::create_dir_all(&self.uploads)
            .await
            .map_err(|error| DomainError::internal("phone.sharing.state.failed", error))?;
        let folders = shares
            .iter()
            .map(|(share, path)| (share.name.clone(), path.clone()));
        let store = Arc::new(LocalStore::new(folders.collect::<BTreeMap<_, _>>()));
        let shares = shares.into_iter().map(|(share, _)| share).collect();
        let files = Arc::new(FileService::new(shares, store.clone()));
        let repository = Arc::new(UploadFiles::new(self.uploads.clone()));
        let uploads = Arc::new(UploadService::new(files.clone(), store, repository));
        Ok(Some(Agent {
            server,
            key,
            tls: Arc::new(tls),
            files,
            uploads,
        }))
    }

    /// What the other devices see. A folder on a card that is not in the phone is left out, but
    /// keeps its name: another folder must not appear under it.
    fn shares(&self, folders: &[SharedFolder]) -> DomainResult<Vec<(Share, PathBuf)>> {
        let mut shares: Vec<(Share, PathBuf)> = Vec::new();
        let mut taken = HashSet::new();
        for folder in folders {
            let path = EntryPath::parse(&folder.path)?;
            let storage = self
                .storages
                .iter()
                .find(|storage| storage.share.as_str() == folder.share);
            let wanted = match path.as_str() {
                "" => storage.map_or(folder.share.as_str(), |storage| &storage.name),
                _ => path.name(),
            };
            let name = share_name(wanted, |name| taken.contains(name));
            taken.insert(name.clone());
            let Some(storage) = storage else { continue };
            let access = match folder.access {
                ShareAccess::ReadOnly => Access::ReadOnly,
                ShareAccess::ReadWrite => Access::ReadWrite,
            };
            let share = Share {
                name: ShareName::parse(&name)?,
                access,
                networks: Vec::new(),
            };
            shares.push((share, storage.path.join(path.as_str())));
        }
        Ok(shares)
    }

    async fn register(&self, connection: String, name: &str) -> DomainResult<Registration> {
        let (address, _, server) = self.connections.fileso(&connection).await?;
        let request = RegisterDeviceRequest {
            name: name.to_owned(),
            kind: DeviceKind::Phone,
        };
        let answer: DetailsResponse<RegisteredDevice> = server
            .call(Method::POST, "/api/devices", Some(&request))
            .await?;
        Ok(Registration {
            connection,
            address,
            name: name.to_owned(),
            device: answer.data.device.id,
            key: self.vault.seal(&answer.data.key).await?,
        })
    }

    /// The server may be gone for good, so this only tries.
    async fn deregister(&self, registration: Option<&Registration>) {
        let Some(registration) = registration else {
            return;
        };
        let removed = async {
            let (_, _, server) = self.connections.fileso(&registration.connection).await?;
            server
                .delete(&format!("/api/devices/{}", registration.device))
                .await
        };
        if let Err(error) = removed.await {
            tracing::warn!(error = %error, "phone.sharing.deregister.failed");
        }
    }
}

fn status(stored: &Stored) -> SharingStatus {
    SharingStatus {
        sharing: stored.sharing.clone().unwrap_or_default(),
        device: stored
            .registration
            .as_ref()
            .map(|known| known.device.clone()),
    }
}

/// `Camera Roll` becomes `camera-roll`, and the next one `camera-roll-2`.
fn share_name(folder: &str, is_taken: impl Fn(&str) -> bool) -> String {
    let mut name = String::new();
    for symbol in folder.to_lowercase().chars() {
        if symbol.is_ascii_alphanumeric() {
            name.push(symbol);
        } else if !name.is_empty() && !name.ends_with('-') {
            name.push('-');
        }
    }
    name.truncate(LONGEST_SHARE);
    let name = match name.trim_end_matches('-') {
        "" => "folder",
        name => name,
    };
    let numbered = (2..).map(|number: u32| format!("{name}-{number}"));
    std::iter::once(name.to_owned())
        .chain(numbered)
        .find(|name| !is_taken(name))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_shares_after_their_folders() {
        assert_eq!(share_name("Camera Roll", |_| false), "camera-roll");
        assert_eq!(share_name("  (Übung) ", |_| false), "bung");
        assert_eq!(share_name("写真", |_| false), "folder");
        assert_eq!(share_name("Music", |name| name == "music"), "music-2");
    }

    #[tokio::test]
    async fn keeps_the_name_of_a_folder_while_the_card_of_another_is_missing() {
        struct Plain;

        #[async_trait::async_trait]
        impl Vault for Plain {
            async fn seal(&self, secret: &str) -> DomainResult<String> {
                Ok(secret.to_owned())
            }

            async fn open(&self, sealed: &str) -> DomainResult<String> {
                Ok(sealed.to_owned())
            }
        }

        let state = tempfile::tempdir().expect("state");
        let main = Storage {
            share: ShareName::parse("main").expect("share"),
            name: "Main Storage".to_owned(),
            path: PathBuf::from("/main"),
            removable: false,
        };
        let vault = Arc::new(Plain);
        let connections = Connections::load(state.path().into(), "/api".into(), vault.clone());
        let connections = Arc::new(connections.await);
        let service =
            SharingService::load(state.path().into(), vec![main], connections, vault).await;
        let folders = ["card", "main"].map(|share| SharedFolder {
            share: share.to_owned(),
            path: "Music".to_owned(),
            access: ShareAccess::ReadOnly,
        });
        let shares = service.shares(&folders).expect("shares");
        let names: Vec<_> = shares
            .iter()
            .map(|(share, _)| share.name.as_str())
            .collect();
        assert_eq!(names, ["music-2"]);
    }
}
