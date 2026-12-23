use std::sync::Arc;
use std::time::SystemTime;

use uuid::Uuid;

use crate::domains::devices::entities::{Device, DeviceKey, DeviceKind, DeviceName};
use crate::domains::devices::repositories::DeviceRepository;
use crate::domains::files::Caller;
use crate::shared::errors::{DomainError, DomainResult};

/// The owner's devices. A caller without an account learns nothing about them.
pub struct DeviceService {
    devices: Arc<dyn DeviceRepository>,
}

impl DeviceService {
    pub fn new(devices: Arc<dyn DeviceRepository>) -> Self {
        Self { devices }
    }

    /// Fails unless `caller` may use devices.
    pub fn admit(caller: Caller) -> DomainResult<()> {
        match caller {
            Caller::Owner => Ok(()),
            Caller::Network(_) => Err(DomainError::forbidden("Sign in to use your devices.")),
        }
    }

    /// The key is shown this one time.
    pub async fn register(
        &self,
        caller: Caller,
        name: DeviceName,
        kind: DeviceKind,
    ) -> DomainResult<(Device, DeviceKey)> {
        Self::admit(caller)?;
        let device = Device {
            id: Uuid::new_v4(),
            name,
            kind,
            created_at: SystemTime::now(),
            seen_at: None,
        };
        let key = DeviceKey::generate()?;
        self.devices.create(&device, key.digest()).await?;
        Ok((device, key))
    }

    /// Oldest first.
    pub async fn list(&self, caller: Caller) -> DomainResult<Vec<Device>> {
        Self::admit(caller)?;
        self.devices.list().await
    }

    /// The key stops working. The files on the device stay.
    pub async fn remove(&self, caller: Caller, id: Uuid) -> DomainResult<()> {
        Self::admit(caller)?;
        if self.devices.delete(id).await? {
            Ok(())
        } else {
            Err(DomainError::not_found("Device", id.to_string()))
        }
    }

    /// The device that `key` belongs to.
    pub async fn identify(&self, key: &DeviceKey) -> DomainResult<Option<Device>> {
        self.devices.find_by_key(key.digest()).await
    }

    /// Records that the device connected or disconnected just now. `false` when the owner removed
    /// it meanwhile.
    pub async fn saw(&self, id: Uuid) -> DomainResult<bool> {
        self.devices.mark_seen(id, SystemTime::now()).await
    }
}
