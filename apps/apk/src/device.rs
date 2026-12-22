//! Calls `DevicePlugin.kt`.

use std::path::PathBuf;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
use tauri::{Manager, Wry};

pub struct Device(PluginHandle<Wry>);

#[derive(Deserialize)]
pub struct Volumes {
    /// Whether Android lets the app read the files.
    pub allowed: bool,
    pub volumes: Vec<Volume>,
}

#[derive(Deserialize)]
pub struct Volume {
    /// Stays the same for a card. The main storage may have none.
    pub id: Option<String>,
    pub name: String,
    pub path: PathBuf,
    pub primary: bool,
}

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("device")
        .setup(|app, api| {
            let handle = api.register_android_plugin("com.host39.fileso", "DevicePlugin")?;
            app.manage(Device(handle));
            Ok(())
        })
        .build()
}

impl Device {
    pub async fn volumes(&self) -> Result<Volumes, String> {
        self.call("volumes", json!({})).await
    }

    pub async fn open_access_settings(&self) -> Result<(), String> {
        self.act("openAccessSettings", json!({})).await
    }

    pub async fn open_file(&self, path: PathBuf) -> Result<(), String> {
        self.act("openFile", json!({ "paths": [path] })).await
    }

    pub async fn share_files(&self, paths: Vec<PathBuf>) -> Result<(), String> {
        self.act("shareFiles", json!({ "paths": paths })).await
    }

    /// Android answers with an empty object.
    async fn act(&self, command: &str, args: Value) -> Result<(), String> {
        self.call::<Value>(command, args).await.map(drop)
    }

    async fn call<T: DeserializeOwned>(&self, command: &str, args: Value) -> Result<T, String> {
        self.0
            .run_mobile_plugin_async(command, args)
            .await
            .map_err(|error| {
                tracing::error!(command, error = %error, "app.device.failed");
                "Android could not do this.".to_owned()
            })
    }
}
