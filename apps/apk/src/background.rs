//! Keeps the app alive while it copies files or shares folders, and only then.

use std::time::Duration;

use fileso_phone::{Activity, Phone};
use tauri::async_runtime::JoinHandle;
use tokio::sync::watch;

use crate::device::Device;

/// Most copies on the phone itself are over before anyone could leave the app.
const PATIENCE: Duration = Duration::from_secs(2);

/// A phone that is served, together with what tells Android about it.
pub struct Running {
    pub phone: Phone,
    task: JoinHandle<()>,
}

impl Running {
    pub fn new(phone: Phone, device: Device) -> Self {
        let task = tauri::async_runtime::spawn(report(device, phone.activity(), phone.sharing()));
        Self { phone, task }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn report(
    device: Device,
    mut activity: watch::Receiver<Activity>,
    mut sharing: watch::Receiver<bool>,
) {
    let mut is_kept = false;
    loop {
        let now = activity.borrow_and_update().clone();
        let shares = *sharing.borrow_and_update();
        let is_needed = now.active > 0 || shares;
        if is_needed && !is_kept {
            is_kept = true;
            tokio::time::sleep(PATIENCE).await;
            continue;
        }
        is_kept = is_needed;
        // `Device` logs what fails. Without the service the app runs until Android stops it.
        let _told = if is_needed {
            device.keep_active(&now).await
        } else {
            device.rest().await
        };
        let changed = tokio::select! {
            changed = activity.changed() => changed,
            changed = sharing.changed() => changed,
        };
        if changed.is_err() {
            return;
        }
    }
}
