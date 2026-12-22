use fileso_core::{BoxError, DomainError, Place};

/// How a server proves who it is, when nothing vouches for it yet.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Identity {
    /// SHA-256 of the host key or certificate, the way other tools show it.
    pub fingerprint: String,
    /// The person trusted another one before.
    pub changed: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum Failure {
    #[error("not found")]
    NotFound,
    #[error("exists")]
    Exists,
    #[error("folder not empty")]
    NotEmpty,
    #[error("not a {0}")]
    WrongKind(&'static str),
    #[error("denied")]
    Denied,
    #[error("no space")]
    Full,
    #[error("in use")]
    Busy,
    #[error("invalid name")]
    BadName,
    #[error("sign-in failed")]
    SignIn,
    #[error("identity not trusted")]
    NotTrusted(Identity),
    #[error("no encryption")]
    NotEncrypted,
    #[error("not supported")]
    Unsupported,
    #[error("unreachable: {0}")]
    Unreachable(BoxError),
    /// The connection broke in the middle.
    #[error("connection lost: {0}")]
    Lost(BoxError),
    /// The server said no without a reason that fits another variant.
    #[error("refused: {0}")]
    Refused(String),
}

impl Failure {
    pub fn lost(error: impl Into<BoxError>) -> Self {
        Self::Lost(error.into())
    }

    pub fn unreachable(error: impl Into<BoxError>) -> Self {
        Self::Unreachable(error.into())
    }

    /// The message a person can act on. `place` is what the operation was about.
    pub fn about(self, place: &Place) -> DomainError {
        let path = &place.path;
        let rule = |message: &str, code: &str| DomainError::business_rule(message, code);
        match self {
            Self::NotFound if path.is_root() => rule(
                "The server does not have this folder or share.",
                "REMOTE_FOLDER_NOT_FOUND",
            ),
            Self::NotFound => DomainError::not_found("Entry", path.as_str()),
            Self::Exists => rule(&format!("'{path}' already exists."), "ENTRY_EXISTS"),
            Self::NotEmpty => rule(
                &format!("The folder '{path}' is not empty."),
                "FOLDER_NOT_EMPTY",
            ),
            Self::WrongKind(expected) => rule(
                &format!("'{path}' is not a {expected}."),
                "WRONG_ENTRY_KIND",
            ),
            Self::Denied => {
                DomainError::forbidden(format!("The server does not allow this with '{path}'."))
            }
            Self::Full => rule(
                "There is not enough space left on the server.",
                "STORAGE_FULL",
            ),
            Self::Busy => rule(
                &format!("Another program is using '{path}'."),
                "ENTRY_IN_USE",
            ),
            Self::BadName => {
                DomainError::validation("The server does not accept this name.").with_field("path")
            }
            Self::SignIn => rule(
                "The server did not accept the user name or password.",
                "REMOTE_SIGN_IN_FAILED",
            ),
            Self::NotTrusted(identity) => rule(
                if identity.changed {
                    "The server identifies itself differently than before."
                } else {
                    "Nothing vouches for this server yet."
                },
                "REMOTE_NOT_TRUSTED",
            )
            .with_context("fingerprint", identity.fingerprint)
            .with_context("changed", identity.changed),
            Self::NotEncrypted => rule(
                "The server does not offer encryption.",
                "REMOTE_NOT_ENCRYPTED",
            ),
            Self::Unsupported => rule("The server cannot do this.", "REMOTE_NOT_SUPPORTED"),
            Self::Unreachable(error) => {
                tracing::warn!(error, "remote.connect.failed");
                rule("The server cannot be reached.", "REMOTE_UNREACHABLE")
            }
            Self::Lost(error) => {
                tracing::warn!(error, "remote.connection.lost");
                rule("The connection to the server broke off.", "REMOTE_LOST")
            }
            Self::Refused(reason) => {
                tracing::warn!(reason, "remote.request.refused");
                rule(&format!("The server refused: {reason}"), "REMOTE_REFUSED")
            }
        }
    }
}
