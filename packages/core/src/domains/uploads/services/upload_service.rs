use std::future::poll_fn;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use uuid::Uuid;

use crate::domains::files::{ByteStream, Caller, FileService, Place, Replace};
use crate::domains::uploads::entities::{Part, Upload, UploadState};
use crate::domains::uploads::repositories::{OpenPart, PartStore, UploadRepository};
use crate::domains::uploads::services::turns::{Turn, Turns};
use crate::shared::errors::{DomainError, DomainResult};

const PATIENCE: Duration = Duration::from_secs(UploadService::KEPT_DAYS * 24 * 60 * 60);
/// How long a finished upload can still be asked about, for a client that missed the answer.
const MEMORY: Duration = Duration::from_secs(24 * 60 * 60);
/// A crash loses at most this many received bytes.
const CHECKPOINT: u64 = 16 * 1024 * 1024;

pub struct NewUpload {
    pub target: Place,
    pub size: u64,
    pub replace: Replace,
}

/// Receives files in as many requests as it takes. What is on disk and in the repository always
/// allows going on, after a dropped connection as well as after a crash.
pub struct UploadService {
    files: Arc<FileService>,
    parts: Arc<dyn PartStore>,
    uploads: Arc<dyn UploadRepository>,
    turns: Turns,
}

impl UploadService {
    /// How long an upload waits for its next byte before it is deleted.
    pub const KEPT_DAYS: u64 = 7;

    pub fn new(
        files: Arc<FileService>,
        parts: Arc<dyn PartStore>,
        uploads: Arc<dyn UploadRepository>,
    ) -> Self {
        Self {
            files,
            parts,
            uploads,
            turns: Turns::default(),
        }
    }

    /// Refuses at once what could not be stored at the end.
    pub async fn create(&self, caller: Caller, new: NewUpload) -> DomainResult<Upload> {
        let NewUpload {
            target,
            size,
            replace,
        } = new;
        self.files.changeable(caller, &target)?;
        self.parts.check(&target, size, &replace).await?;
        let mut upload = Upload {
            part: Part {
                id: Uuid::new_v4(),
                folder: Place::new(target.share.clone(), target.path.parent()),
            },
            caller,
            target,
            replace,
            size,
            received: 0,
            state: UploadState::Receiving,
            expires_at: SystemTime::now() + PATIENCE,
        };
        self.uploads.create(&upload).await?;
        if size == 0 {
            self.parts.open_part(&upload.part, 0).await?.sync().await?;
            self.complete(&mut upload).await?;
        }
        Ok(upload)
    }

    /// The uploads `caller` may continue, and those that finished recently. Newest first.
    pub async fn list(&self, caller: Caller) -> DomainResult<Vec<Upload>> {
        let mut uploads = self.uploads.list().await?;
        uploads.retain(|upload| self.admits(caller, upload));
        Ok(uploads)
    }

    pub async fn find(&self, caller: Caller, id: Uuid) -> DomainResult<Upload> {
        self.uploads
            .find(id)
            .await?
            .filter(|upload| self.admits(caller, upload))
            .ok_or_else(|| DomainError::not_found("Upload", id.to_string()))
    }

    /// Where to go on. Ends a request that is still sending, so the answer stays true.
    pub async fn resume(&self, caller: Caller, id: Uuid) -> DomainResult<Upload> {
        self.find(caller, id).await?;
        let _turn = self.turns.take(id).await;
        let mut upload = self.find(caller, id).await?;
        upload.check_open()?;
        if upload.state == UploadState::Receiving {
            self.open(&upload).await?;
            if upload.is_complete() {
                // The server failed at the very end.
                self.complete(&mut upload).await?;
            }
        }
        Ok(upload)
    }

    /// Adds `content` at `offset`, which must be where the upload is. Keeps what arrived when the
    /// content breaks off. The last byte gives the file its name.
    pub async fn append(
        &self,
        caller: Caller,
        id: Uuid,
        offset: u64,
        content: ByteStream,
    ) -> DomainResult<Upload> {
        self.find(caller, id).await?;
        let turn = self.turns.take(id).await;
        let mut upload = self.find(caller, id).await?;
        self.files.changeable(caller, &upload.target)?;
        upload.check_open()?;
        if offset != upload.received {
            return Err(DomainError::business_rule(
                format!("The upload continues at byte {}.", upload.received),
                Self::WRONG_OFFSET,
            ));
        }
        if upload.state == UploadState::Finished {
            return Ok(upload);
        }
        self.receive(&mut upload, content, &turn).await?;
        if upload.is_complete() {
            self.complete(&mut upload).await?;
        }
        Ok(upload)
    }

    /// The code [`UploadService::append`] refuses a wrong offset with.
    pub const WRONG_OFFSET: &str = "UPLOAD_OFFSET_MISMATCH";

    /// Decides for a blocked upload: stores it as `target`.
    pub async fn finish(
        &self,
        caller: Caller,
        id: Uuid,
        target: Place,
        replace: Replace,
    ) -> DomainResult<Upload> {
        self.find(caller, id).await?;
        let _turn = self.turns.take(id).await;
        let mut upload = self.find(caller, id).await?;
        if !upload.is_complete() || upload.state == UploadState::Finished {
            return Err(DomainError::business_rule(
                "Only an upload that has all its bytes and is not stored yet can be finished.",
                "UPLOAD_NOT_BLOCKED",
            ));
        }
        self.files.changeable(caller, &target)?;
        upload.target = target;
        upload.replace = replace;
        self.complete(&mut upload).await?;
        Ok(upload)
    }

    /// Forgets the upload and deletes what arrived. A finished file stays.
    pub async fn cancel(&self, caller: Caller, id: Uuid) -> DomainResult<()> {
        self.find(caller, id).await?;
        let _turn = self.turns.take(id).await;
        let upload = self.find(caller, id).await?;
        self.remove(&upload).await
    }

    /// Deletes expired uploads and returns how many. One that fails is tried again next time.
    pub async fn purge(&self) -> DomainResult<u64> {
        let now = SystemTime::now();
        let mut removed = 0;
        let mut failure = None;
        for expired in self.uploads.list_expired(now).await? {
            let _turn = self.turns.take(expired.id()).await;
            // It may have gone on since the list was read.
            let current = self.uploads.find(expired.id()).await?;
            let Some(upload) = current.filter(|upload| upload.expires_at <= now) else {
                continue;
            };
            match self.remove(&upload).await {
                Ok(()) => removed += 1,
                Err(error) => failure = Some(error),
            }
        }
        failure.map_or(Ok(removed), Err)
    }

    /// The operator can close a share while an upload is unfinished.
    fn admits(&self, caller: Caller, upload: &Upload) -> bool {
        upload.belongs_to(caller) && self.files.readable(caller, &upload.target).is_ok()
    }

    async fn open(&self, upload: &Upload) -> DomainResult<Box<dyn OpenPart>> {
        let opened = self.parts.open_part(&upload.part, upload.received).await;
        opened.map_err(|error| match error {
            // Deleted by hand, or its folder moved.
            DomainError::EntityNotFound { .. } => {
                DomainError::not_found("Upload", upload.id().to_string())
            }
            error => error,
        })
    }

    async fn receive(
        &self,
        upload: &mut Upload,
        mut content: ByteStream,
        turn: &Turn,
    ) -> DomainResult<()> {
        let mut part = self.open(upload).await?;
        let mut written = upload.received;
        let outcome = loop {
            let chunk = tokio::select! {
                biased;
                () = turn.interrupted() => break Err(interrupted()),
                chunk = poll_fn(|context| content.as_mut().poll_next(context)) => chunk,
            };
            let bytes = match chunk {
                None => break Ok(()),
                Some(Ok(bytes)) => bytes,
                Some(Err(_)) => break Err(interrupted()),
            };
            let length = bytes.len() as u64;
            if length > upload.size - written {
                break Err(DomainError::validation(
                    "The upload is longer than announced.",
                ));
            }
            if let Err(error) = part.write(bytes).await {
                break Err(error);
            }
            written += length;
            if written - upload.received >= CHECKPOINT {
                self.checkpoint(upload, part.as_mut(), written).await?;
            }
        };
        if written > upload.received {
            self.checkpoint(upload, part.as_mut(), written).await?;
        }
        outcome
    }

    /// The repository only ever counts bytes that are on disk.
    async fn checkpoint(
        &self,
        upload: &mut Upload,
        part: &mut dyn OpenPart,
        written: u64,
    ) -> DomainResult<()> {
        part.sync().await?;
        upload.received = written;
        upload.expires_at = SystemTime::now() + PATIENCE;
        self.uploads.update(upload).await
    }

    async fn complete(&self, upload: &mut Upload) -> DomainResult<()> {
        let published = self
            .parts
            .publish(&upload.part, &upload.target, &upload.replace)
            .await;
        let result = match published {
            Ok(_) => {
                upload.state = UploadState::Finished;
                upload.expires_at = SystemTime::now() + MEMORY;
                Ok(())
            }
            // The server's own failure: the same request can work later.
            Err(error @ DomainError::Internal { .. }) => return Err(error),
            Err(error) => {
                upload.state = UploadState::Blocked {
                    code: error.code().to_owned(),
                    message: error.to_string(),
                };
                Err(error)
            }
        };
        self.uploads.update(upload).await?;
        result
    }

    async fn remove(&self, upload: &Upload) -> DomainResult<()> {
        if upload.state != UploadState::Finished {
            self.parts.discard(&upload.part).await?;
        }
        self.uploads.delete(upload.id()).await
    }
}

fn interrupted() -> DomainError {
    DomainError::new(
        "The upload stopped before the file was complete.",
        "UPLOAD_INTERRUPTED",
    )
}
