use std::io;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use fileso_core::{
    Caller, DomainError, DomainResult, EntryPath, Part, Place, Replace, ShareName, Upload,
    UploadRepository, UploadState,
};
use serde::{Deserialize, Serialize};
use tokio::fs;
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

/// Uploads as a JSON file each in a folder, for a device without a database.
pub struct UploadFiles {
    folder: PathBuf,
}

#[derive(Deserialize, Serialize)]
struct Record {
    /// Newest first in lists.
    created_at: Duration,
    expires_at: Duration,
    address: Option<std::net::IpAddr>,
    part_share: String,
    part_folder: String,
    share: String,
    path: String,
    replace: ReplaceRecord,
    size: u64,
    received: u64,
    state: StateRecord,
}

#[derive(Deserialize, Serialize)]
enum ReplaceRecord {
    Never,
    Always,
    Revision(String),
}

#[derive(Deserialize, Serialize)]
enum StateRecord {
    Receiving,
    Blocked { code: String, message: String },
    Finished,
}

impl UploadFiles {
    /// `folder` must exist.
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    fn file(&self, id: Uuid) -> PathBuf {
        self.folder.join(format!("{id}.json"))
    }

    async fn read(&self, id: Uuid) -> DomainResult<Option<Record>> {
        let bytes = match fs::read(self.file(id)).await {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(failed("read", error)),
        };
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|error| failed("parse", error))
    }

    /// A crash leaves the old record or the new one.
    async fn write(&self, id: Uuid, record: &Record) -> DomainResult<()> {
        let bytes = serde_json::to_vec(record).map_err(|error| failed("print", error))?;
        let draft = self.folder.join(format!("{id}.draft"));
        let written = async {
            let mut file = fs::File::create(&draft).await?;
            file.write_all(&bytes).await?;
            file.sync_all().await?;
            fs::rename(&draft, self.file(id)).await
        };
        written.await.map_err(|error| failed("write", error))
    }

    async fn all(&self) -> DomainResult<Vec<(Duration, Upload)>> {
        let list = |error| failed("list", error);
        let mut files = fs::read_dir(&self.folder).await.map_err(list)?;
        let mut uploads = Vec::new();
        while let Some(file) = files.next_entry().await.map_err(list)? {
            let name = file.file_name();
            let id = name.to_str().and_then(|name| name.strip_suffix(".json"));
            let Some(id) = id.and_then(|id| id.parse().ok()) else {
                continue;
            };
            if let Some(record) = self.read(id).await? {
                uploads.push((record.created_at, record.upload(id)?));
            }
        }
        uploads.sort_by_key(|(created_at, _)| std::cmp::Reverse(*created_at));
        Ok(uploads)
    }
}

impl Record {
    fn new(upload: &Upload, created_at: Duration) -> Self {
        Self {
            created_at,
            expires_at: since_epoch(upload.expires_at),
            address: match upload.caller {
                Caller::Owner => None,
                Caller::Network(address) => Some(address),
            },
            part_share: upload.part.folder.share.to_string(),
            part_folder: upload.part.folder.path.to_string(),
            share: upload.target.share.to_string(),
            path: upload.target.path.to_string(),
            replace: match &upload.replace {
                Replace::Never => ReplaceRecord::Never,
                Replace::Always => ReplaceRecord::Always,
                Replace::Revision(revision) => ReplaceRecord::Revision(revision.clone()),
            },
            size: upload.size,
            received: upload.received,
            state: match &upload.state {
                UploadState::Receiving => StateRecord::Receiving,
                UploadState::Finished => StateRecord::Finished,
                UploadState::Blocked { code, message } => StateRecord::Blocked {
                    code: code.clone(),
                    message: message.clone(),
                },
            },
        }
    }

    fn upload(self, id: Uuid) -> DomainResult<Upload> {
        let place = |share: &str, path: &str| {
            DomainResult::Ok(Place::new(
                ShareName::parse(share)?,
                EntryPath::parse(path)?,
            ))
        };
        Ok(Upload {
            part: Part {
                id,
                folder: place(&self.part_share, &self.part_folder)?,
            },
            caller: self.address.map_or(Caller::Owner, Caller::Network),
            target: place(&self.share, &self.path)?,
            replace: match self.replace {
                ReplaceRecord::Never => Replace::Never,
                ReplaceRecord::Always => Replace::Always,
                ReplaceRecord::Revision(revision) => Replace::Revision(revision),
            },
            size: self.size,
            received: self.received,
            state: match self.state {
                StateRecord::Receiving => UploadState::Receiving,
                StateRecord::Finished => UploadState::Finished,
                StateRecord::Blocked { code, message } => UploadState::Blocked { code, message },
            },
            expires_at: UNIX_EPOCH + self.expires_at,
        })
    }
}

fn since_epoch(time: SystemTime) -> Duration {
    time.duration_since(UNIX_EPOCH).unwrap_or_default()
}

fn failed(operation: &str, error: impl std::error::Error + Send + Sync + 'static) -> DomainError {
    DomainError::internal(format!("storage.uploads.{operation}.failed"), error)
}

#[async_trait]
impl UploadRepository for UploadFiles {
    async fn create(&self, upload: &Upload) -> DomainResult<()> {
        let record = Record::new(upload, since_epoch(SystemTime::now()));
        self.write(upload.id(), &record).await
    }

    async fn find(&self, id: Uuid) -> DomainResult<Option<Upload>> {
        let record = self.read(id).await?;
        record.map(|record| record.upload(id)).transpose()
    }

    async fn list(&self) -> DomainResult<Vec<Upload>> {
        let uploads = self.all().await?;
        Ok(uploads.into_iter().map(|(_, upload)| upload).collect())
    }

    async fn list_expired(&self, now: SystemTime) -> DomainResult<Vec<Upload>> {
        let mut uploads = self.list().await?;
        uploads.retain(|upload| upload.expires_at <= now);
        Ok(uploads)
    }

    async fn update(&self, upload: &Upload) -> DomainResult<()> {
        match self.read(upload.id()).await? {
            Some(old) => {
                let record = Record::new(upload, old.created_at);
                self.write(upload.id(), &record).await
            }
            None => Ok(()),
        }
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        match fs::remove_file(self.file(id)).await {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(failed("delete", error)),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn upload(path: &str, expires_at: u64) -> Upload {
        let place = |path| {
            Place::new(
                ShareName::parse("inbox").expect("name"),
                EntryPath::parse(path).expect("path"),
            )
        };
        Upload {
            part: Part {
                id: Uuid::new_v4(),
                folder: place(""),
            },
            caller: Caller::Owner,
            target: place(path),
            replace: Replace::Never,
            size: 10,
            received: 0,
            state: UploadState::Receiving,
            expires_at: UNIX_EPOCH + Duration::from_secs(expires_at),
        }
    }

    #[tokio::test]
    async fn keeps_every_field_of_an_upload() -> DomainResult<()> {
        let folder = tempfile::tempdir().expect("folder");
        let uploads = UploadFiles::new(folder.path().to_owned());
        let mut first = upload("a.txt", 100);
        let second = upload("b.txt", 200);
        uploads.create(&first).await?;
        uploads.create(&second).await?;
        std::fs::write(folder.path().join("notes.txt"), "not an upload").expect("written");

        first.received = 10;
        first.replace = Replace::Revision("1-2".to_owned());
        first.state = UploadState::Blocked {
            code: "ENTRY_CHANGED".to_owned(),
            message: "It changed.".to_owned(),
        };
        uploads.update(&first).await?;
        assert_eq!(uploads.find(first.id()).await?, Some(first.clone()));
        assert_eq!(uploads.list().await?, [second.clone(), first.clone()]);
        let now = UNIX_EPOCH + Duration::from_secs(150);
        assert_eq!(uploads.list_expired(now).await?, [first.clone()]);

        uploads.delete(first.id()).await?;
        uploads.delete(first.id()).await?;
        uploads.update(&first).await?;
        assert_eq!(uploads.list().await?, [second]);
        Ok(())
    }
}
