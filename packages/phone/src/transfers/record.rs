use fileso_contracts::{LocationDto, StartTransferRequest, TransferDto, TransferState};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// One chosen file or folder on its way.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Record {
    pub id: u64,
    pub source: LocationDto,
    pub target: LocationDto,
    pub moves: bool,
    pub overwrite: bool,
    pub state: TransferState,
    pub message: Option<String>,
    pub finished_at: Option<Timestamp>,
    /// What to copy, folders before what is in them. `None` until it is counted.
    pub steps: Option<Vec<Step>>,
    /// Links and special files, which stay behind.
    pub skipped: u64,
    /// The unfinished upload of the first file that is not done.
    pub upload: Option<String>,
    /// Bytes of that file which have arrived.
    pub part: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Step {
    /// Below the source and the target. Empty for the chosen file or folder itself.
    pub path: String,
    pub folder: bool,
    pub size: u64,
    pub revision: String,
    pub done: bool,
}

impl Record {
    pub fn new(id: u64, request: StartTransferRequest) -> Self {
        Self {
            id,
            source: request.source,
            target: request.target,
            moves: request.moves,
            overwrite: request.overwrite,
            state: TransferState::Waiting,
            message: None,
            finished_at: None,
            steps: None,
            skipped: 0,
            upload: None,
            part: 0,
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(self.state, TransferState::Waiting | TransferState::Running)
    }

    pub fn size(&self) -> u64 {
        self.steps.iter().flatten().map(|step| step.size).sum()
    }

    pub fn sent(&self) -> u64 {
        let done = self.steps.iter().flatten().filter(|step| step.done);
        done.map(|step| step.size).sum::<u64>() + self.part
    }

    pub fn dto(&self, speed: u64) -> TransferDto {
        TransferDto {
            id: self.id.to_string(),
            source: self.source.clone(),
            target: self.target.clone(),
            moves: self.moves,
            size: self.size(),
            sent: self.sent(),
            speed,
            state: self.state,
            message: self.message.clone(),
            finished_at: self.finished_at.map(|time| time.to_string()),
        }
    }
}

/// `path` below `location`.
pub fn below(location: &LocationDto, path: &str) -> LocationDto {
    let path = match (location.path.as_str(), path) {
        (own, "") => own.to_owned(),
        ("", path) => path.to_owned(),
        (own, path) => format!("{own}/{path}"),
    };
    LocationDto {
        path,
        ..location.clone()
    }
}

pub fn name(location: &LocationDto) -> &str {
    let last = location.path.rsplit('/').next().unwrap_or_default();
    if last.is_empty() {
        &location.share
    } else {
        last
    }
}
