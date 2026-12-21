use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use fileso_core::{Caller, DomainError};

use crate::error_handler::HttpError;

/// Who a request for files comes from. A layer around the file routes inserts it as an extension.
#[derive(Clone, Copy, Debug)]
pub struct FileCaller(pub Caller);

impl<S: Send + Sync> FromRequestParts<S> for FileCaller {
    type Rejection = HttpError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let caller = parts.extensions.get::<Self>().copied();
        caller.ok_or_else(|| {
            DomainError::internal(
                "middleware.caller.missing",
                "no layer identifies the caller",
            )
            .into()
        })
    }
}
