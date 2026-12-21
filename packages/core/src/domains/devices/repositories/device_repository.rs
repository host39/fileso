use std::time::SystemTime;

use async_trait::async_trait;
use uuid::Uuid;

use crate::domains::devices::entities::Device;
use crate::shared::errors::DomainResult;

#[async_trait]
pub trait DeviceRepository: Send + Sync {
    async fn create(&self, device: &Device, key_digest: [u8; 32]) -> DomainResult<()>;

    async fn find_by_key(&self, key_digest: [u8; 32]) -> DomainResult<Option<Device>>;

    /// Oldest first.
    async fn list(&self) -> DomainResult<Vec<Device>>;

    /// `false` when there is no such device.
    async fn mark_seen(&self, id: Uuid, now: SystemTime) -> DomainResult<bool>;

    /// `false` when there is no such device.
    async fn delete(&self, id: Uuid) -> DomainResult<bool>;
}
