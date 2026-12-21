use fileso_core::BoxError;

use crate::config::{connect_options, pool_options};
use crate::types::DbPool;
use crate::{DbConfig, Env};

/// A single session in which a temporary table, made by `create`, hides the real one.
pub async fn scratch(create: &'static str) -> Result<DbPool, BoxError> {
    let config = DbConfig::parse(&Env::load())?;
    let pool = pool_options(&config)
        .max_connections(1)
        .connect_with(connect_options(&config))
        .await?;
    sqlx::query(create).execute(&pool).await?;
    Ok(pool)
}
