use std::time::SystemTime;

use uuid::Uuid;

use crate::domains::files::{Caller, Place, Replace};
use crate::shared::errors::{DomainError, DomainResult};

/// Where the bytes of an unfinished upload are: a hidden file in the folder the upload was
/// started for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Part {
    pub id: Uuid,
    pub folder: Place,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UploadState {
    Receiving,
    /// Every byte arrived, but the file cannot take its place, for example because the name was
    /// taken meanwhile. Someone has to decide.
    Blocked {
        code: String,
        message: String,
    },
    Finished,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Upload {
    pub part: Part,
    /// Who started it. Anyone else without an account cannot see it.
    pub caller: Caller,
    /// The path the file gets once it is complete.
    pub target: Place,
    pub replace: Replace,
    pub size: u64,
    /// Bytes that are safely on disk. The next one to send.
    pub received: u64,
    pub state: UploadState,
    pub expires_at: SystemTime,
}

impl Upload {
    pub fn id(&self) -> Uuid {
        self.part.id
    }

    pub fn is_complete(&self) -> bool {
        self.received == self.size
    }

    pub fn belongs_to(&self, caller: Caller) -> bool {
        caller == Caller::Owner || caller == self.caller
    }

    /// Fails with the reason the upload is blocked for.
    pub fn check_open(&self) -> DomainResult<()> {
        match &self.state {
            UploadState::Blocked { code, message } => {
                Err(DomainError::business_rule(message.as_str(), code.as_str()))
            }
            UploadState::Receiving | UploadState::Finished => Ok(()),
        }
    }
}
