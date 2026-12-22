//! What the page can ask for. `apps/web/src/phone/bridge.ts` has the other end.

use std::path::PathBuf;

use fileso_core::{EntryPath, ShareName};
use fileso_phone::{Phone, Storage};
use serde::Deserialize;
use tauri::{AppHandle, Manager, State};
use tokio::sync::Mutex;

use crate::device::{Device, Volume};

/// Serves the files while the app may read them.
#[derive(Default)]
pub struct Files(Mutex<Option<Phone>>);

#[derive(Deserialize)]
pub struct Place {
    share: String,
    path: String,
}

/// The address to fetch files from, or `None` while Android does not allow it. The page asks again
/// whenever it comes to the front, because access and cards come and go.
#[tauri::command]
pub async fn connect(
    app: AppHandle,
    device: State<'_, Device>,
    phone: State<'_, Files>,
) -> Result<Option<String>, String> {
    let found = device.volumes().await?;
    let mut running = phone.0.lock().await;
    if !found.allowed {
        *running = None;
        return Ok(None);
    }
    let storages: Vec<Storage> = found.volumes.into_iter().filter_map(storage).collect();
    if let Some(current) = running.as_ref()
        && current.storages() == storages
    {
        return Ok(Some(current.address().to_owned()));
    }
    let state = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;
    let started = Phone::start(storages, state.join("files"), origin())
        .await
        .map_err(|error| error.to_string())?;
    let address = started.address().to_owned();
    *running = Some(started);
    Ok(Some(address))
}

#[tauri::command]
pub async fn open_access_settings(device: State<'_, Device>) -> Result<(), String> {
    device.open_access_settings().await
}

#[tauri::command]
pub async fn open_file(
    device: State<'_, Device>,
    phone: State<'_, Files>,
    file: Place,
) -> Result<(), String> {
    let path = phone.find(&file).await?;
    device.open_file(path).await
}

#[tauri::command]
pub async fn share_files(
    device: State<'_, Device>,
    phone: State<'_, Files>,
    files: Vec<Place>,
) -> Result<(), String> {
    let mut paths = Vec::new();
    for place in &files {
        paths.push(phone.find(place).await?);
    }
    device.share_files(paths).await
}

impl Files {
    /// Where a file is on the phone.
    async fn find(&self, place: &Place) -> Result<PathBuf, String> {
        let path = EntryPath::parse(&place.path).map_err(|error| error.to_string())?;
        let phone = self.0.lock().await;
        let storages = phone.iter().flat_map(Phone::storages);
        storages
            .into_iter()
            .find(|storage| storage.share.as_str() == place.share)
            .map(|storage| storage.path.join(path.as_str()))
            .ok_or_else(|| "This storage is not in the phone.".to_owned())
    }
}

fn storage(volume: Volume) -> Option<Storage> {
    let (share, name) = if volume.primary {
        ("phone".to_owned(), "Phone Storage".to_owned())
    } else {
        (volume.id?.to_lowercase(), volume.name)
    };
    Some(Storage {
        share: ShareName::parse(&share).ok()?,
        name,
        path: volume.path,
        removable: !volume.primary,
    })
}

/// Where the page comes from.
fn origin() -> &'static str {
    if tauri::is_dev() {
        "http://localhost:4000"
    } else {
        "http://tauri.localhost"
    }
}
