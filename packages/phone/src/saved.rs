use std::io;
use std::path::PathBuf;

use fileso_core::{DomainError, DomainResult};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tokio::fs;
use tokio::io::AsyncWriteExt;

/// A value in a JSON file of the app.
pub struct Saved {
    file: PathBuf,
}

impl Saved {
    pub fn new(file: PathBuf) -> Self {
        Self { file }
    }

    /// The default when nothing is saved, or when it cannot be read any more.
    pub async fn load<T: Default + DeserializeOwned>(&self) -> T {
        let loaded = match fs::read(&self.file).await {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(io::Error::other),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return T::default(),
            Err(error) => Err(error),
        };
        loaded.unwrap_or_else(|error| {
            tracing::error!(error = %error, file = %self.file.display(), "phone.saved.unreadable");
            T::default()
        })
    }

    /// A crash leaves the old value or the new one. One caller at a time.
    pub async fn store(&self, value: &impl Serialize) -> DomainResult<()> {
        let failed = |error| DomainError::internal("phone.saved.write.failed", error);
        let bytes = serde_json::to_vec(value).map_err(|error| failed(error.into()))?;
        let draft = self.file.with_extension("draft");
        let written = async {
            let mut file = fs::File::create(&draft).await?;
            file.write_all(&bytes).await?;
            file.sync_all().await?;
            fs::rename(&draft, &self.file).await
        };
        written.await.map_err(failed)
    }
}
