//! The composition root prepares the schema before building the HTTP app.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use fileso_core::{BoxError, FileService};
use fileso_database::operations::migrate;
use fileso_database::{DbPool, Env};
use fileso_logger::LoggerOptions;
use fileso_storage::LocalStore;
use rsauth::{AuthConfig, RsAuth};

use crate::config::{AppConfig, Shares};
use crate::{AppDependencies, create_app};

/// How often expired sessions and old sign-in failures are deleted.
const PURGE_INTERVAL: Duration = Duration::from_secs(60 * 60);

pub struct ApiContext {
    pub config: AppConfig,
    pub app: Router,
    pub db: DbPool,
}

impl ApiContext {
    /// Builds the context from the process environment. Must run inside a Tokio runtime.
    pub async fn create() -> Result<Self, BoxError> {
        let env = Env::load();
        let config = AppConfig::parse(&env)?;
        let shares = match &config.shares_file {
            Some(path) => Shares::read(path)?,
            None => Shares::default(),
        };
        let auth_config = AuthConfig::parse(&auth_vars(&env))?;
        fileso_logger::init(LoggerOptions {
            environment: config.environment,
            level: config.log_level,
        })?;

        let db = fileso_database::create_pool(&config.db);
        migrate::prepare(&db, config.auto_migrate).await?;
        let auth = RsAuth::builder()
            .pool(db.clone())
            .config(auth_config)
            .build()
            .await?;
        tokio::spawn(purge(auth.clone()));

        let app = create_app(AppDependencies {
            config: config.clone(),
            db: db.clone(),
            auth,
            files: file_service(shares),
        });
        Ok(Self { config, app, db })
    }
}

fn file_service(shares: Shares) -> Arc<FileService> {
    if shares.shares.is_empty() {
        tracing::warn!("api.shares.none");
    }
    let store = LocalStore::new(shares.folders);
    // Not fatal: the disk of one share must not take the others down.
    for share in store.unavailable() {
        tracing::warn!(share = %share, "api.shares.unavailable");
    }
    Arc::new(FileService::new(shares.shares, Arc::new(store)))
}

/// rsauth's variables. Access tokens are on unless the operator turns them off, because file
/// managers and scripts cannot sign in.
fn auth_vars(env: &Env) -> HashMap<String, String> {
    let mut vars = env.vars().clone();
    vars.entry("AUTH_ACCESS_TOKENS".to_owned())
        .or_insert_with(|| "true".to_owned());
    vars
}

async fn purge(auth: RsAuth) {
    let mut hourly = tokio::time::interval(PURGE_INTERVAL);
    loop {
        hourly.tick().await;
        match auth.service().purge().await {
            Ok(removed) => tracing::debug!(removed, "api.auth.purged"),
            Err(error) => tracing::warn!(error = %error, "api.auth.purge.failed"),
        }
    }
}
