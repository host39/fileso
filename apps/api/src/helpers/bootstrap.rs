//! The composition root prepares the schema before building the HTTP app.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use fileso_core::{BoxError, DeviceService, FileService, UploadService};
use fileso_database::operations::migrate;
use fileso_database::{DbPool, Env, SqlxDeviceRepository, SqlxUploadRepository};
use fileso_logger::LoggerOptions;
use fileso_storage::{LocalStore, Shares};
use rsauth::{AuthConfig, RsAuth};

use crate::config::AppConfig;
use crate::{AppDependencies, create_app};

/// How often expired sessions, old sign-in failures and abandoned uploads are deleted.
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
        let store = Arc::new(open_shares(&shares));
        let files = Arc::new(FileService::new(shares.shares.clone(), store.clone()));
        let repository = Arc::new(SqlxUploadRepository::new(db.clone()));
        let uploads = Arc::new(UploadService::new(files.clone(), store, repository));
        let devices = DeviceService::new(Arc::new(SqlxDeviceRepository::new(db.clone())));
        tokio::spawn(purge(auth.clone(), uploads.clone()));

        let app = create_app(AppDependencies {
            config: config.clone(),
            db: db.clone(),
            auth,
            shares,
            files,
            uploads,
            devices: Arc::new(devices),
        });
        Ok(Self { config, app, db })
    }
}

fn open_shares(shares: &Shares) -> LocalStore {
    if shares.shares.is_empty() {
        tracing::warn!("api.shares.none");
    }
    let store = LocalStore::new(shares.folders.clone());
    // Not fatal: the disk of one share must not take the others down.
    for share in store.unavailable() {
        tracing::warn!(share = %share, "api.shares.unavailable");
    }
    store
}

/// rsauth's variables. Access tokens are on unless the operator turns them off, because file
/// managers and scripts cannot sign in.
fn auth_vars(env: &Env) -> HashMap<String, String> {
    let mut vars = env.vars().clone();
    vars.entry("AUTH_ACCESS_TOKENS".to_owned())
        .or_insert_with(|| "true".to_owned());
    vars
}

async fn purge(auth: RsAuth, uploads: Arc<UploadService>) {
    let mut hourly = tokio::time::interval(PURGE_INTERVAL);
    loop {
        hourly.tick().await;
        report("accounts", auth.service().purge().await);
        report("uploads", uploads.purge().await);
    }
}

fn report(what: &str, purged: Result<u64, impl std::error::Error>) {
    match purged {
        Ok(removed) => tracing::debug!(what, removed, "api.purged"),
        Err(error) => tracing::warn!(what, error = %error, "api.purge.failed"),
    }
}
