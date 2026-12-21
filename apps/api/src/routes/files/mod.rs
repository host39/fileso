//! Files in the shares: browse and change (`entries`), download and upload (`content`).

mod content;
mod entries;
mod serializer;
#[cfg(test)]
mod tests;

use fileso_core::{DomainResult, EntryPath, Place, Replace, ShareName};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
pub use crate::routes::files::content::{incoming, revision, send_file, text};

/// Routes that answer within the request deadline.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(entries::shares))
        .routes(routes!(entries::list))
        .routes(routes!(entries::details))
        .routes(routes!(entries::create_folder))
}

/// Routes that take as long as the files need.
pub fn transfers() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(content::download, content::upload))
        .routes(routes!(entries::delete))
        .routes(routes!(entries::copy))
        .routes(routes!(entries::rename))
}

pub fn place(share: &str, path: &str) -> DomainResult<Place> {
    Ok(Place::new(
        ShareName::parse(share)?,
        EntryPath::parse(path)?,
    ))
}

pub fn replace(overwrite: bool) -> Replace {
    if overwrite {
        Replace::Always
    } else {
        Replace::Never
    }
}
