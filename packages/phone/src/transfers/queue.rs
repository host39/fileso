use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use fileso_contracts::{LocationDto, StartTransferRequest, TransferDto, TransferState};
use fileso_core::{DomainError, DomainResult};
use futures_util::FutureExt;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use tokio::sync::watch;
use tokio::task::AbortHandle;

use crate::saved::Saved;
use crate::transfers::client::{Client, Problem};
use crate::transfers::record::{Record, name};
use crate::transfers::work::{Shared, Work};

const AT_ONCE: usize = 2;
const PAUSES: [Duration; 5] = [
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(5),
    Duration::from_secs(10),
    Duration::from_secs(30),
];
/// Failures in a row, without a byte in between, until a person has to look at it.
const TRIES: usize = 10;
/// Finished transfers that are remembered.
const REMEMBERED: usize = 100;
/// The speed is that of the last few seconds.
const SAMPLED: Duration = Duration::from_secs(5);

/// What the notification of the app shows.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Activity {
    /// Transfers that are waiting or running.
    pub active: usize,
    /// The first one that is running.
    pub name: String,
    pub percent: u8,
}

/// Every transfer, the oldest first.
pub struct Queue {
    client: Client,
    saved: Saved,
    saving: tokio::sync::Mutex<()>,
    state: Mutex<State>,
    activity: watch::Sender<Activity>,
}

#[derive(Default)]
struct State {
    last: u64,
    all: Vec<Shared>,
    running: HashMap<u64, AbortHandle>,
    samples: HashMap<u64, VecDeque<(Instant, u64)>>,
}

#[derive(Default, Deserialize, Serialize)]
struct Stored {
    last: u64,
    transfers: Vec<Record>,
}

impl Queue {
    /// Goes on with what was running when the app ended.
    pub async fn load(client: Client, saved: Saved) -> Arc<Self> {
        let Stored { last, transfers } = saved.load().await;
        let all = transfers.into_iter().map(|mut record| {
            if record.state == TransferState::Running {
                record.state = TransferState::Waiting;
                record.message = None;
            }
            Shared::new(record)
        });
        let queue = Arc::new(Self {
            client,
            saved,
            saving: tokio::sync::Mutex::default(),
            state: Mutex::new(State {
                last,
                all: all.collect(),
                ..State::default()
            }),
            activity: watch::Sender::default(),
        });
        queue.start_waiting();
        queue
    }

    pub fn activity(&self) -> watch::Receiver<Activity> {
        self.activity.subscribe()
    }

    pub fn list(&self) -> Vec<TransferDto> {
        let mut state = self.state();
        let State { all, samples, .. } = &mut *state;
        let dto = |shared: &Shared| {
            let record = shared.get();
            let speed = samples
                .get_mut(&record.id)
                .map_or(0, |samples| measure(samples, record.sent()));
            record.dto(speed)
        };
        all.iter().map(dto).collect()
    }

    pub async fn add(self: &Arc<Self>, request: StartTransferRequest) -> DomainResult<TransferDto> {
        let StartTransferRequest { source, target, .. } = &request;
        if source.path.is_empty() || target.path.is_empty() {
            return Err(DomainError::validation("Name a file or folder.").with_field("path"));
        }
        let inside = format!("{}/", source.path);
        let nested = (&source.device, &source.share) == (&target.device, &target.share)
            && (target.path == source.path || target.path.starts_with(&inside));
        if nested {
            return Err(DomainError::business_rule(
                "A folder cannot go into itself.",
                "NESTED_DESTINATION",
            ));
        }
        let dto = {
            let mut state = self.state();
            state.last += 1;
            let record = Record::new(state.last, request);
            let dto = record.dto(0);
            state.all.push(Shared::new(record));
            dto
        };
        self.store().await;
        self.start_waiting();
        Ok(dto)
    }

    pub async fn pause(self: &Arc<Self>, id: &str) -> DomainResult<()> {
        let record = self.find(id)?;
        self.stop(&record);
        record.with(|record| {
            if record.is_active() {
                record.state = TransferState::Paused;
                record.message = None;
            }
        });
        self.store().await;
        self.start_waiting();
        Ok(())
    }

    pub async fn resume(self: &Arc<Self>, id: &str) -> DomainResult<()> {
        self.find(id)?.with(|record| {
            if matches!(record.state, TransferState::Paused | TransferState::Failed) {
                record.state = TransferState::Waiting;
                record.message = None;
            }
        });
        self.store().await;
        self.start_waiting();
        Ok(())
    }

    /// Stops it and deletes the file that is half there. Files that arrived whole stay.
    pub async fn cancel(self: &Arc<Self>, id: &str) -> DomainResult<()> {
        let record = self.find(id)?;
        self.stop(&record);
        let Record {
            id, target, upload, ..
        } = record.get();
        self.state().all.retain(|other| other.get().id != id);
        self.store().await;
        self.start_waiting();
        if let Some(upload) = upload {
            // In the background: a server that is away would hold up the answer. It deletes the
            // upload by itself after a week.
            let client = self.client.clone();
            tokio::spawn(async move {
                let _canceled = client.cancel(target.device.as_deref(), &upload).await;
            });
        }
        Ok(())
    }

    /// Decides about a name that is taken.
    pub async fn settle(self: &Arc<Self>, id: &str, overwrite: bool) -> DomainResult<()> {
        let shared = self.find(id)?;
        let record = shared.get();
        if record.state != TransferState::Taken {
            return Ok(());
        }
        let mut target = record.target.clone();
        if !overwrite {
            target = self.free(target).await.map_err(refused)?;
        }
        let arrived = self.redirect(&record, &target, overwrite).await;
        shared.with(|record| {
            record.target = target;
            record.overwrite = overwrite;
            record.upload = None;
            record.part = 0;
            record.state = TransferState::Waiting;
            record.message = None;
            for step in record.steps.iter_mut().flatten() {
                // A folder with a new name starts over.
                step.done = (step.done && overwrite) || arrived;
            }
        });
        self.store().await;
        self.start_waiting();
        Ok(())
    }

    /// Gives a single file that arrived whole its new name. Any other upload would still go to the
    /// old one, so it ends. Returns whether nothing is left to send.
    async fn redirect(&self, record: &Record, target: &LocationDto, overwrite: bool) -> bool {
        let Some(upload) = &record.upload else {
            return false;
        };
        let is_single = record.steps.as_ref().is_some_and(|steps| steps.len() == 1);
        if is_single && record.sent() == record.size() {
            let finished = self.client.finish(target, upload, overwrite).await;
            if finished.is_ok() {
                return true;
            }
        }
        let _canceled = self.client.cancel(target.device.as_deref(), upload).await;
        false
    }

    /// Stops everything, for a [`Queue::load`] later on.
    pub fn halt(&self) {
        for (_, running) in self.state().running.drain() {
            running.abort();
        }
    }

    pub async fn clear_finished(&self) {
        let finished = |record: &Shared| record.get().state == TransferState::Finished;
        self.state().all.retain(|record| !finished(record));
        self.store().await;
    }

    /// The first of `name`, `name (2)`, `name (3)` that is not taken.
    async fn free(&self, target: LocationDto) -> Result<LocationDto, Problem> {
        let (folder, wanted) = target.path.rsplit_once('/').unwrap_or(("", &target.path));
        let parent = LocationDto {
            path: folder.to_owned(),
            ..target.clone()
        };
        let entries = self.client.list(&parent).await?;
        let taken: HashSet<_> = entries.iter().map(|entry| entry.name.as_str()).collect();
        let name = free_name(wanted, &taken);
        Ok(crate::transfers::record::below(&parent, &name))
    }

    fn stop(&self, record: &Shared) {
        let id = record.get().id;
        let running = self.state().running.remove(&id);
        if let Some(running) = running {
            running.abort();
        }
    }

    fn find(&self, id: &str) -> DomainResult<Shared> {
        let found = id.parse().ok().and_then(|id: u64| {
            let state = self.state();
            state
                .all
                .iter()
                .find(|record| record.get().id == id)
                .cloned()
        });
        found.ok_or_else(|| DomainError::not_found("Transfer", id))
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn start_waiting(self: &Arc<Self>) {
        let mut state = self.state();
        let waiting: Vec<_> = state
            .all
            .iter()
            .filter(|record| record.get().state == TransferState::Waiting)
            .cloned()
            .collect();
        for record in waiting {
            if state.running.len() >= AT_ONCE {
                break;
            }
            let id = record.with(|record| {
                record.state = TransferState::Running;
                record.id
            });
            state.samples.insert(id, VecDeque::new());
            let queue = self.clone();
            let task = tokio::spawn(async move {
                queue.repeat(&record).await;
                queue.state().running.remove(&id);
                queue.store().await;
                queue.start_waiting();
            });
            state.running.insert(id, task.abort_handle());
        }
        drop(state);
        self.report();
    }

    /// Tries until it is done, or trying again makes no sense.
    async fn repeat(self: &Arc<Self>, record: &Shared) {
        let save = || self.store().boxed();
        let work = Work {
            client: &self.client,
            record,
            save: &save,
        };
        let (mut failures, mut known) = (0, record.get().sent());
        loop {
            let Err(problem) = work.run().await else {
                record.with(finish);
                return;
            };
            let sent = record.get().sent();
            failures = if sent > known { 1 } else { failures + 1 };
            known = sent;
            tracing::warn!(code = problem.code, failures, "phone.transfers.interrupted");
            let changed = problem.code == crate::transfers::client::CHANGED;
            if !(changed || problem.is_passing()) || failures >= TRIES {
                record.with(|record| give_up(record, &problem));
                return;
            }
            let pause = PAUSES[(failures - 1).min(PAUSES.len() - 1)];
            record.with(|record| {
                record.message = Some(format!("{} Trying again soon.", problem.message));
            });
            tokio::time::sleep(pause).await;
            record.with(|record| record.message = None);
        }
    }

    async fn store(&self) {
        self.report();
        let _saving = self.saving.lock().await;
        let stored = {
            let mut state = self.state();
            forget_old(&mut state.all);
            Stored {
                last: state.last,
                transfers: state.all.iter().map(Shared::get).collect(),
            }
        };
        if let Err(error) = self.saved.store(&stored).await {
            tracing::error!(error = %error, "phone.transfers.save.failed");
        }
    }

    /// Tells the app what to show. Call it now and then for the percentage.
    pub fn report(&self) {
        let records: Vec<_> = self.state().all.iter().map(Shared::get).collect();
        let running = records
            .iter()
            .find(|record| record.state == TransferState::Running);
        let activity = Activity {
            active: records.iter().filter(|record| record.is_active()).count(),
            name: running.map_or_else(String::new, |record| name(&record.target).to_owned()),
            percent: running.map_or(0, |record| {
                let percent = record.sent() * 100 / record.size().max(1);
                u8::try_from(percent).unwrap_or(100)
            }),
        };
        self.activity.send_if_modified(|known| {
            let changed = *known != activity;
            *known = activity;
            changed
        });
    }
}

fn finish(record: &mut Record) {
    record.state = TransferState::Finished;
    record.finished_at = Some(Timestamp::now());
    if record.skipped > 0 && record.message.is_none() {
        let skipped = record.skipped;
        record.message = Some(format!("Left out {skipped} links or special files."));
    }
    // The totals stay, the list can be long.
    let size = record.size();
    record.steps = Some(vec![crate::transfers::record::Step {
        path: String::new(),
        folder: false,
        size,
        revision: String::new(),
        done: true,
    }]);
}

fn give_up(record: &mut Record, problem: &Problem) {
    if problem.code == "ENTRY_EXISTS" {
        record.state = TransferState::Taken;
        record.message = Some(format!("{} already exists.", name(&record.target)));
    } else {
        record.state = TransferState::Failed;
        record.message = Some(problem.message.clone());
    }
}

fn refused(problem: Problem) -> DomainError {
    DomainError::business_rule(problem.message, problem.code)
}

fn forget_old(all: &mut Vec<Shared>) {
    let finished = |record: &Shared| record.get().state == TransferState::Finished;
    let mut surplus = all
        .iter()
        .filter(|record| finished(record))
        .count()
        .saturating_sub(REMEMBERED);
    all.retain(|record| {
        let forgotten = surplus > 0 && finished(record);
        surplus -= usize::from(forgotten);
        !forgotten
    });
}

/// Bytes per second, from now and the calls before.
fn measure(samples: &mut VecDeque<(Instant, u64)>, sent: u64) -> u64 {
    let now = Instant::now();
    samples.push_back((now, sent));
    while samples.len() > 2
        && samples
            .get(1)
            .is_some_and(|(time, _)| now - *time > SAMPLED)
    {
        samples.pop_front();
    }
    let Some((time, before)) = samples.front() else {
        return 0;
    };
    let passed = u64::try_from((now - *time).as_millis()).unwrap_or(u64::MAX);
    if passed < 500 {
        return 0;
    }
    sent.saturating_sub(*before).saturating_mul(1000) / passed
}

fn free_name(name: &str, taken: &HashSet<&str>) -> String {
    let (stem, ending) = match name.rfind('.') {
        Some(dot) if dot > 0 => name.split_at(dot),
        _ => (name, ""),
    };
    let numbered = (2..).map(|number: u64| format!("{stem} ({number}){ending}"));
    std::iter::once(name.to_owned())
        .chain(numbered)
        .find(|name| !taken.contains(name.as_str()))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_free_name() {
        let taken = HashSet::from(["a.txt", "a (2).txt", ".hidden"]);
        assert_eq!(free_name("a.txt", &taken), "a (3).txt");
        assert_eq!(free_name("b.txt", &taken), "b.txt");
        assert_eq!(free_name(".hidden", &taken), ".hidden (2)");
    }
}
