use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use fileso_core::{
    Caller, DomainError, DomainResult, EntryPath, Part, Place, Replace, ShareName, Upload,
    UploadRepository, UploadState,
};
use sqlx::FromRow;
use uuid::Uuid;

use crate::types::DbPool;

pub struct SqlxUploadRepository {
    pool: DbPool,
}

impl SqlxUploadRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct UploadRow {
    id: Uuid,
    expires_at: f64,
    size: i64,
    received: i64,
    overwrite: bool,
    finished: bool,
    address: Option<String>,
    part_share: String,
    part_folder: String,
    share: String,
    path: String,
    revision: Option<String>,
    problem_code: Option<String>,
    problem_message: Option<String>,
}

/// The columns of [`UploadRow`]. A macro, because sqlx takes only literals as queries.
macro_rules! select {
    ($rest:literal) => {
        concat!(
            "SELECT id, extract(epoch FROM expires_at)::double precision AS expires_at, size, ",
            "received, overwrite, finished, address, part_share, part_folder, share, path, ",
            "revision, problem_code, problem_message FROM uploads ",
            $rest
        )
    };
}

impl TryFrom<UploadRow> for Upload {
    type Error = DomainError;

    fn try_from(row: UploadRow) -> DomainResult<Self> {
        let place = |share: &str, path: &str| {
            DomainResult::Ok(Place::new(
                ShareName::parse(share)?,
                EntryPath::parse(path)?,
            ))
        };
        Ok(Self {
            part: Part {
                id: row.id,
                folder: place(&row.part_share, &row.part_folder)?,
            },
            caller: match row.address {
                None => Caller::Owner,
                Some(address) => {
                    Caller::Network(address.parse().map_err(|error| failed("address", error))?)
                }
            },
            target: place(&row.share, &row.path)?,
            replace: match (row.overwrite, row.revision) {
                (false, _) => Replace::Never,
                (true, None) => Replace::Always,
                (true, Some(revision)) => Replace::Revision(revision),
            },
            size: row.size.unsigned_abs(),
            received: row.received.unsigned_abs(),
            state: match (row.finished, row.problem_code, row.problem_message) {
                (true, ..) => UploadState::Finished,
                (false, Some(code), Some(message)) => UploadState::Blocked { code, message },
                (false, ..) => UploadState::Receiving,
            },
            expires_at: UNIX_EPOCH + Duration::from_secs_f64(row.expires_at.max(0.0)),
        })
    }
}

/// What [`UploadRepository::update`] can change, as columns.
struct Changes<'a> {
    expires_at: f64,
    received: i64,
    overwrite: bool,
    finished: bool,
    revision: Option<&'a str>,
    problem: Option<(&'a str, &'a str)>,
}

impl<'a> Changes<'a> {
    fn of(upload: &'a Upload) -> DomainResult<Self> {
        Ok(Self {
            expires_at: seconds(upload.expires_at),
            received: count(upload.received)?,
            overwrite: upload.replace != Replace::Never,
            finished: upload.state == UploadState::Finished,
            revision: match &upload.replace {
                Replace::Revision(revision) => Some(revision),
                Replace::Never | Replace::Always => None,
            },
            problem: match &upload.state {
                UploadState::Blocked { code, message } => Some((code, message)),
                UploadState::Receiving | UploadState::Finished => None,
            },
        })
    }
}

fn seconds(time: SystemTime) -> f64 {
    time.duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

fn count(bytes: u64) -> DomainResult<i64> {
    i64::try_from(bytes).map_err(|_| DomainError::validation("The file is too large."))
}

fn failed(operation: &str, error: impl std::error::Error + Send + Sync + 'static) -> DomainError {
    DomainError::internal(format!("database.uploads.{operation}.failed"), error)
}

fn uploads(rows: Vec<UploadRow>) -> DomainResult<Vec<Upload>> {
    rows.into_iter().map(Upload::try_from).collect()
}

#[async_trait]
impl UploadRepository for SqlxUploadRepository {
    async fn create(&self, upload: &Upload) -> DomainResult<()> {
        let changes = Changes::of(upload)?;
        let address = match upload.caller {
            Caller::Owner => None,
            Caller::Network(address) => Some(address.to_string()),
        };
        sqlx::query(
            "INSERT INTO uploads (id, expires_at, size, received, overwrite, finished, address, \
             part_share, part_folder, share, path, revision) \
             VALUES ($1, to_timestamp($2), $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        )
        .bind(upload.id())
        .bind(changes.expires_at)
        .bind(count(upload.size)?)
        .bind(changes.received)
        .bind(changes.overwrite)
        .bind(changes.finished)
        .bind(address)
        .bind(upload.part.folder.share.as_str())
        .bind(upload.part.folder.path.as_str())
        .bind(upload.target.share.as_str())
        .bind(upload.target.path.as_str())
        .bind(changes.revision)
        .execute(&self.pool)
        .await
        .map_err(|error| failed("create", error))?;
        Ok(())
    }

    async fn find(&self, id: Uuid) -> DomainResult<Option<Upload>> {
        sqlx::query_as::<_, UploadRow>(select!("WHERE id = $1"))
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(|error| failed("find", error))?
            .map(Upload::try_from)
            .transpose()
    }

    async fn list(&self) -> DomainResult<Vec<Upload>> {
        sqlx::query_as(select!("ORDER BY created_at DESC, id"))
            .fetch_all(&self.pool)
            .await
            .map_err(|error| failed("list", error))
            .and_then(uploads)
    }

    async fn list_expired(&self, now: SystemTime) -> DomainResult<Vec<Upload>> {
        sqlx::query_as(select!("WHERE expires_at <= to_timestamp($1)"))
            .bind(seconds(now))
            .fetch_all(&self.pool)
            .await
            .map_err(|error| failed("list-expired", error))
            .and_then(uploads)
    }

    async fn update(&self, upload: &Upload) -> DomainResult<()> {
        let changes = Changes::of(upload)?;
        let (code, message) = changes.problem.unzip();
        sqlx::query(
            "UPDATE uploads SET expires_at = to_timestamp($2), received = $3, overwrite = $4, \
             finished = $5, share = $6, path = $7, revision = $8, problem_code = $9, \
             problem_message = $10 WHERE id = $1",
        )
        .bind(upload.id())
        .bind(changes.expires_at)
        .bind(changes.received)
        .bind(changes.overwrite)
        .bind(changes.finished)
        .bind(upload.target.share.as_str())
        .bind(upload.target.path.as_str())
        .bind(changes.revision)
        .bind(code)
        .bind(message)
        .execute(&self.pool)
        .await
        .map_err(|error| failed("update", error))?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        sqlx::query("DELETE FROM uploads WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|error| failed("delete", error))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use fileso_core::BoxError;

    use crate::config::{connect_options, pool_options};
    use crate::{DbConfig, Env};

    #[tokio::test]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn keeps_every_field_of_an_upload() -> Result<(), BoxError> {
        let config = DbConfig::parse(&Env::load())?;
        // A temporary table of the same shape hides the real one from this single session.
        let pool = pool_options(&config)
            .max_connections(1)
            .connect_with(connect_options(&config))
            .await?;
        sqlx::query("CREATE TEMPORARY TABLE uploads (LIKE public.uploads INCLUDING ALL)")
            .execute(&pool)
            .await?;
        let repository = SqlxUploadRepository::new(pool.clone());
        let place = |share: &str, path: &str| {
            DomainResult::Ok(Place::new(
                ShareName::parse(share)?,
                EntryPath::parse(path)?,
            ))
        };
        let now = UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        let mut upload = Upload {
            part: Part {
                id: Uuid::new_v4(),
                folder: place("inbox", "")?,
            },
            caller: Caller::Network("fd00::7".parse()?),
            target: place("inbox", "a.txt")?,
            replace: Replace::Never,
            size: 10,
            received: 0,
            state: UploadState::Receiving,
            expires_at: now,
        };
        repository.create(&upload).await?;
        assert_eq!(repository.find(upload.id()).await?, Some(upload.clone()));

        upload.received = 10;
        upload.target = place("inbox", "reports/b.txt")?;
        upload.replace = Replace::Revision("1-2".to_owned());
        upload.state = UploadState::Blocked {
            code: "ENTRY_CHANGED".to_owned(),
            message: "It changed.".to_owned(),
        };
        repository.update(&upload).await?;
        assert_eq!(repository.list().await?, [upload.clone()]);
        assert_eq!(repository.list_expired(now).await?, [upload.clone()]);
        let earlier = now - Duration::from_secs(1);
        assert!(repository.list_expired(earlier).await?.is_empty());

        repository.delete(upload.id()).await?;
        assert_eq!(repository.find(upload.id()).await?, None);
        pool.close().await;
        Ok(())
    }
}
