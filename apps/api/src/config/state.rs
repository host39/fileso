use std::sync::Arc;

use fileso_core::{FileService, UploadService};
use fileso_database::DbPool;

use crate::config::AppConfig;

/// Shared state handed to every handler via `State<AppState>`.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: DbPool,
    pub files: Arc<FileService>,
    pub uploads: Arc<UploadService>,
}
