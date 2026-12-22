use async_trait::async_trait;
use fileso_core::DomainResult;

/// Encrypts passwords with a key that only this phone has.
#[async_trait]
pub trait Vault: Send + Sync {
    async fn seal(&self, secret: &str) -> DomainResult<String>;

    async fn open(&self, sealed: &str) -> DomainResult<String>;
}
