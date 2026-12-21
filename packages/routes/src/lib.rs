//! The routes over shares, for whoever serves them: the server for its own folders, a device for
//! the folders it offers. The caller comes from a layer around them that inserts
//! [`FileCaller`](fileso_middleware::FileCaller).

pub mod dav;
pub mod files;
pub mod uploads;

use std::sync::Arc;

use fileso_core::{FileService, UploadService};
use utoipa_axum::router::OpenApiRouter;

/// What the routes serve, and under which paths they are mounted.
#[derive(Clone)]
pub struct FilesState {
    pub files: Arc<FileService>,
    pub uploads: Arc<UploadService>,
    /// The prefix of [`quick`] and [`transfers`], such as `/api`.
    pub api: Arc<str>,
    /// The prefix of [`dav::router`], such as `/dav`.
    pub dav: Arc<str>,
}

/// JSON routes that answer within a request deadline.
pub fn quick() -> OpenApiRouter<FilesState> {
    files::router().merge(uploads::router())
}

/// JSON routes that take as long as the files need. They limit how long a client may be silent.
pub fn transfers() -> OpenApiRouter<FilesState> {
    files::transfers().merge(uploads::transfers())
}
