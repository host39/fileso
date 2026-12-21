//! Uploads that survive a dropped connection. `tus` speaks the tus 1.0 protocol, `manage` lists
//! uploads and settles blocked ones as JSON. See `docs/transfers.md`.

mod manage;
mod tus;

use fileso_core::{DomainError, DomainResult};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::FilesState;

/// Routes that answer within the request deadline.
pub fn router() -> OpenApiRouter<FilesState> {
    OpenApiRouter::new()
        .routes(routes!(manage::list, tus::create))
        .routes(routes!(manage::details, tus::offset, tus::cancel))
        .routes(routes!(manage::finish))
}

/// Routes that take as long as the files need.
pub fn transfers() -> OpenApiRouter<FilesState> {
    OpenApiRouter::new().routes(routes!(tus::append))
}

/// An id that cannot exist is an upload that does not.
fn upload_id(text: &str) -> DomainResult<Uuid> {
    text.parse()
        .map_err(|_| DomainError::not_found("Upload", text))
}
