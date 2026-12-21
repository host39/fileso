use std::time::SystemTime;

use async_trait::async_trait;
use uuid::Uuid;

use crate::domains::uploads::entities::Upload;
use crate::shared::errors::DomainResult;

#[async_trait]
pub trait UploadRepository: Send + Sync {
    async fn create(&self, upload: &Upload) -> DomainResult<()>;

    async fn find(&self, id: Uuid) -> DomainResult<Option<Upload>>;

    /// Newest first.
    async fn list(&self) -> DomainResult<Vec<Upload>>;

    async fn list_expired(&self, now: SystemTime) -> DomainResult<Vec<Upload>>;

    /// Stores what can change after creation: target, replace, received, state and expiry.
    async fn update(&self, upload: &Upload) -> DomainResult<()>;

    async fn delete(&self, id: Uuid) -> DomainResult<()>;
}
