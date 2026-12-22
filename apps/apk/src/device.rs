//! Calls `DevicePlugin.kt`.

use std::path::PathBuf;

use async_trait::async_trait;
use fileso_core::{DomainError, DomainResult};
use fileso_phone::{Activity, Vault};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
use tauri::{Manager, Wry};

#[derive(Clone)]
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

#[derive(Deserialize)]
struct Text {
    text: String,
}

/// The key is in the key store of Android and cannot leave it.
#[async_trait]
impl Vault for Device {
    async fn seal(&self, secret: &str) -> DomainResult<String> {
        self.crypt("seal", secret).await
    }

    async fn open(&self, sealed: &str) -> DomainResult<String> {
        self.crypt("open", sealed).await
    }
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

    /// Whatever the person decides, servers on the internet can be reached.
    pub async fn allow_network(&self) -> Result<(), String> {
        self.act("allowNetwork", json!({})).await
    }

    pub async fn leave(&self) -> Result<(), String> {
        self.act("leave", json!({})).await
    }

    /// Asks Android not to stop the app in the background, and says why in a notification.
    pub async fn keep_active(&self, activity: &Activity) -> Result<(), String> {
        let args = json!({
            "transfers": activity.active,
            "name": activity.name,
            "percent": activity.percent,
        });
        self.act("keepActive", args).await
    }

    pub async fn rest(&self) -> Result<(), String> {
        self.act("rest", json!({})).await
    }

    /// Android answers with an empty object.
    async fn act(&self, command: &str, args: Value) -> Result<(), String> {
        self.call::<Value>(command, args).await.map(drop)
    }

    async fn crypt(&self, command: &str, text: &str) -> DomainResult<String> {
        let answer: Text = self
            .call(command, json!({ "text": text }))
            .await
            .map_err(|error| DomainError::internal("app.device.vault.failed", error))?;
        Ok(answer.text)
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
