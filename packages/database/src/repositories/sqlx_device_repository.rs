use std::time::SystemTime;

use async_trait::async_trait;
use fileso_core::{Device, DeviceKind, DeviceName, DeviceRepository, DomainError, DomainResult};
use sqlx::FromRow;
use uuid::Uuid;

use crate::repositories::time::{seconds, time};
use crate::types::DbPool;

pub struct SqlxDeviceRepository {
    pool: DbPool,
}

impl SqlxDeviceRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

#[derive(FromRow)]
struct DeviceRow {
    created_at: f64,
    seen_at: Option<f64>,
    id: Uuid,
    name: String,
    kind: String,
}

/// The columns of [`DeviceRow`]. A macro, because sqlx takes only literals as queries.
macro_rules! select {
    ($rest:literal) => {
        concat!(
            "SELECT extract(epoch FROM created_at)::double precision AS created_at, ",
            "extract(epoch FROM seen_at)::double precision AS seen_at, id, name, kind FROM devices ",
            $rest
        )
    };
}

impl TryFrom<DeviceRow> for Device {
    type Error = DomainError;

    fn try_from(row: DeviceRow) -> DomainResult<Self> {
        Ok(Self {
            id: row.id,
            name: DeviceName::parse(&row.name)?,
            kind: parse_kind(&row.kind)?,
            created_at: time(row.created_at),
            seen_at: row.seen_at.map(time),
        })
    }
}

fn kind_name(kind: DeviceKind) -> &'static str {
    match kind {
        DeviceKind::Desktop => "desktop",
        DeviceKind::Laptop => "laptop",
        DeviceKind::Phone => "phone",
        DeviceKind::Server => "server",
    }
}

fn parse_kind(name: &str) -> DomainResult<DeviceKind> {
    match name {
        "desktop" => Ok(DeviceKind::Desktop),
        "laptop" => Ok(DeviceKind::Laptop),
        "phone" => Ok(DeviceKind::Phone),
        "server" => Ok(DeviceKind::Server),
        _ => Err(DomainError::internal(
            "database.devices.kind.unknown",
            name.to_owned(),
        )),
    }
}

fn failed(operation: &str, error: sqlx::Error) -> DomainError {
    DomainError::internal(format!("database.devices.{operation}.failed"), error)
}

#[async_trait]
impl DeviceRepository for SqlxDeviceRepository {
    async fn create(&self, device: &Device, key_digest: [u8; 32]) -> DomainResult<()> {
        sqlx::query(
            "INSERT INTO devices (created_at, seen_at, id, name, kind, key_digest) \
             VALUES (to_timestamp($1), to_timestamp($2), $3, $4, $5, $6)",
        )
        .bind(seconds(device.created_at))
        .bind(device.seen_at.map(seconds))
        .bind(device.id)
        .bind(device.name.as_str())
        .bind(kind_name(device.kind))
        .bind(key_digest.as_slice())
        .execute(&self.pool)
        .await
        .map_err(|error| failed("create", error))?;
        Ok(())
    }

    async fn find_by_key(&self, key_digest: [u8; 32]) -> DomainResult<Option<Device>> {
        sqlx::query_as::<_, DeviceRow>(select!("WHERE key_digest = $1"))
            .bind(key_digest.as_slice())
            .fetch_optional(&self.pool)
            .await
            .map_err(|error| failed("find", error))?
            .map(Device::try_from)
            .transpose()
    }

    async fn list(&self) -> DomainResult<Vec<Device>> {
        let rows: Vec<DeviceRow> = sqlx::query_as(select!("ORDER BY created_at, id"))
            .fetch_all(&self.pool)
            .await
            .map_err(|error| failed("list", error))?;
        rows.into_iter().map(Device::try_from).collect()
    }

    async fn mark_seen(&self, id: Uuid, now: SystemTime) -> DomainResult<bool> {
        let updated = sqlx::query("UPDATE devices SET seen_at = to_timestamp($2) WHERE id = $1")
            .bind(id)
            .bind(seconds(now))
            .execute(&self.pool)
            .await
            .map_err(|error| failed("mark-seen", error))?;
        Ok(updated.rows_affected() > 0)
    }

    async fn delete(&self, id: Uuid) -> DomainResult<bool> {
        let deleted = sqlx::query("DELETE FROM devices WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|error| failed("delete", error))?;
        Ok(deleted.rows_affected() > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::time::Duration;

    use fileso_core::BoxError;

    use crate::repositories::testing::scratch;

    #[tokio::test]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn finds_a_device_by_its_key_until_it_is_deleted() -> Result<(), BoxError> {
        let pool = scratch("CREATE TEMPORARY TABLE devices (LIKE public.devices INCLUDING ALL)");
        let pool = pool.await?;
        let devices = SqlxDeviceRepository::new(pool.clone());
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        let mut device = Device {
            id: Uuid::new_v4(),
            name: DeviceName::parse("Laptop")?,
            kind: DeviceKind::Laptop,
            created_at: now,
            seen_at: None,
        };
        devices.create(&device, [1; 32]).await?;
        assert_eq!(devices.find_by_key([1; 32]).await?, Some(device.clone()));
        assert_eq!(devices.find_by_key([2; 32]).await?, None);

        assert!(devices.mark_seen(device.id, now).await?);
        device.seen_at = Some(now);
        assert_eq!(devices.list().await?, [device.clone()]);

        assert!(devices.delete(device.id).await?);
        assert!(!devices.delete(device.id).await?);
        assert!(!devices.mark_seen(device.id, now).await?);
        pool.close().await;
        Ok(())
    }
}
