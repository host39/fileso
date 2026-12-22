//! One transfer. Every step looks at what is already done, so running it again goes on.

use std::sync::{Arc, Mutex, PoisonError};

use axum::body::{Body, BodyDataStream, Bytes};
use fileso_contracts::{EntryType, LocationDto};
use futures_util::{StreamExt, stream};
use tokio::sync::mpsc;

use crate::transfers::client::{Answer, CHANGED, Client, Problem, broken_off, unreadable};
use crate::transfers::record::{Record, Step, below};

/// Small enough for proxies that limit a request.
const PART: u64 = 64 * 1024 * 1024;

/// The transfer as everyone sees it, while [`Work`] changes it.
#[derive(Clone)]
pub struct Shared(Arc<Mutex<Record>>);

impl Shared {
    pub fn new(record: Record) -> Self {
        Self(Arc::new(Mutex::new(record)))
    }

    pub fn get(&self) -> Record {
        self.with(|record| record.clone())
    }

    pub fn with<T>(&self, change: impl FnOnce(&mut Record) -> T) -> T {
        change(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

pub struct Work<'a> {
    pub client: &'a Client,
    pub record: &'a Shared,
    /// Saves the queue. Called after what must not be forgotten.
    pub save: &'a (dyn Fn() -> futures_util::future::BoxFuture<'a, ()> + Send + Sync),
}

impl Work<'_> {
    pub async fn run(&self) -> Answer<()> {
        if self.record.get().steps.is_none() {
            if self.inside().await? {
                return Ok(());
            }
            self.plan().await?;
        }
        while let Some((index, step)) = self.next() {
            if step.folder {
                self.folder(&step).await?;
            } else {
                self.file(index, &step).await?;
            }
            self.record.with(|record| {
                record.part = 0;
                record.upload = None;
                if let Some(steps) = &mut record.steps {
                    steps[index].done = true;
                }
            });
            (self.save)().await;
        }
        if self.record.get().moves {
            self.clear().await?;
        }
        Ok(())
    }

    fn next(&self) -> Option<(usize, Step)> {
        self.record.with(|record| {
            let steps = record.steps.iter().flatten().enumerate();
            steps
                .filter(|(_, step)| !step.done)
                .map(|(index, step)| (index, step.clone()))
                .next()
        })
    }

    /// Lets the device do it alone, when both ends are on it and it can.
    async fn inside(&self) -> Answer<bool> {
        let Record {
            source,
            target,
            moves,
            overwrite,
            ..
        } = self.record.get();
        if source.device != target.device {
            return Ok(false);
        }
        let how = if moves { "move" } else { "copy" };
        match self.client.within(how, &source, &target, overwrite).await {
            Ok(skipped) => {
                self.record.with(|record| record.skipped = skipped);
                Ok(true)
            }
            // A folder that takes in another one, file by file.
            Err(problem) if problem.code == "WRONG_ENTRY_KIND" && overwrite => Ok(false),
            Err(problem) if problem.code == "COPY_NOT_SUPPORTED" => Ok(false),
            Err(problem) => Err(problem),
        }
    }

    /// Counts what there is to copy.
    async fn plan(&self) -> Answer<()> {
        let source = self.record.get().source;
        let chosen = self.client.entry(&source).await?;
        let step = |path: &str, entry: &fileso_contracts::EntryDto| Step {
            path: path.to_owned(),
            folder: entry.kind == EntryType::Folder,
            size: entry.size,
            revision: entry.revision.clone(),
            done: false,
        };
        let mut steps = vec![step("", &chosen)];
        let mut skipped = 0;
        let mut index = 0;
        while index < steps.len() {
            if steps[index].folder {
                let folder = steps[index].path.clone();
                for entry in self.client.list(&below(&source, &folder)).await? {
                    // What a link leads to is not part of the folder, and a move would delete it.
                    if entry.is_link || entry.kind == EntryType::Other {
                        skipped += 1;
                        continue;
                    }
                    let path = if folder.is_empty() {
                        entry.name.clone()
                    } else {
                        format!("{folder}/{}", entry.name)
                    };
                    steps.push(step(&path, &entry));
                }
            }
            index += 1;
        }
        self.record.with(|record| {
            record.steps = Some(steps);
            record.skipped = skipped;
        });
        (self.save)().await;
        Ok(())
    }

    async fn folder(&self, step: &Step) -> Answer<()> {
        let Record {
            target, overwrite, ..
        } = self.record.get();
        match self.client.create_folder(&below(&target, &step.path)).await {
            // The chosen folder may only join another one when a person said so.
            Err(problem)
                if problem.code == "ENTRY_EXISTS" && (overwrite || !step.path.is_empty()) =>
            {
                Ok(())
            }
            result => result,
        }
    }

    async fn file(&self, index: usize, step: &Step) -> Answer<()> {
        let sent = self.upload(step).await;
        if matches!(&sent, Err(problem) if problem.code == CHANGED) {
            self.refresh(index, step).await?;
        }
        sent
    }

    async fn upload(&self, step: &Step) -> Answer<()> {
        let Record {
            source,
            target,
            overwrite,
            upload,
            ..
        } = self.record.get();
        let (source, target) = (below(&source, &step.path), below(&target, &step.path));
        let device = target.device.as_deref();
        let known = match &upload {
            None => None,
            Some(id) => match self.offset(&target, id, step, overwrite).await {
                Ok(offset) => Some((id.clone(), offset)),
                // It waited for too long.
                Err(problem) if problem.is_missing() => None,
                Err(problem) => return Err(problem),
            },
        };
        let (id, mut offset) = match known {
            Some(known) => known,
            None => match self.client.start(&target, step.size, overwrite).await {
                Ok(id) => (id, 0),
                Err(problem) if problem.code == "UPLOADS_NOT_RESUMABLE" => {
                    return self.whole(&source, &target, step, overwrite).await;
                }
                Err(problem) => return Err(problem),
            },
        };
        self.record.with(|record| {
            record.upload = Some(id.clone());
            record.part = offset;
        });
        (self.save)().await;
        if offset >= step.size {
            return Ok(());
        }
        let content = self.client.content(&source, &step.revision, offset).await?;
        let mut content = Content::new(content, self.record.clone());
        while offset < step.size {
            let length = PART.min(step.size - offset);
            let (sender, body) = channel();
            let (read, appended) = tokio::join!(
                content.send(length, sender),
                self.client.append(device, &id, offset, body)
            );
            // A server that said no knows more than the end that noticed.
            offset = match (read, appended) {
                (_, Ok(offset)) => offset,
                (Err(problem), Err(refused)) if refused.code == "UPLOAD_INTERRUPTED" => {
                    return Err(problem);
                }
                (_, Err(refused)) => return Err(refused),
            };
        }
        Ok(())
    }

    /// The next byte to send. An upload that has every byte but could not take its name, for
    /// example because the connection broke off, tries that again.
    async fn offset(
        &self,
        target: &LocationDto,
        id: &str,
        step: &Step,
        overwrite: bool,
    ) -> Answer<u64> {
        match self.client.offset(target.device.as_deref(), id).await {
            Err(problem) if problem.is_blocked() => {
                self.client.finish(target, id, overwrite).await?;
                Ok(step.size)
            }
            result => result,
        }
    }

    /// Sends the file in one piece, to a server that cannot go on with a part.
    async fn whole(
        &self,
        source: &LocationDto,
        target: &LocationDto,
        step: &Step,
        overwrite: bool,
    ) -> Answer<()> {
        self.record.with(|record| record.part = 0);
        // Refused only after everything was sent, otherwise.
        if !overwrite && self.client.entry(target).await.is_ok() {
            return Err(Problem::new("ENTRY_EXISTS", "The name is taken."));
        }
        if step.size == 0 {
            return self.client.put(target, overwrite, Body::empty()).await;
        }
        let content = self.client.content(source, &step.revision, 0).await?;
        let mut content = Content::new(content, self.record.clone());
        let (sender, body) = channel();
        let (read, stored) = tokio::join!(
            content.send(step.size, sender),
            self.client.put(target, overwrite, body)
        );
        match stored {
            Err(refused) if refused.code == "UPLOAD_INTERRUPTED" => {
                Err(read.err().unwrap_or(refused))
            }
            stored => stored,
        }
    }

    /// Takes the file as it is now, from its first byte.
    async fn refresh(&self, index: usize, step: &Step) -> Answer<()> {
        let Record {
            source,
            target,
            upload,
            ..
        } = self.record.get();
        if let Some(id) = upload {
            // Deleted later if not now.
            let _canceled = self.client.cancel(target.device.as_deref(), &id).await;
        }
        let entry = self.client.entry(&below(&source, &step.path)).await?;
        self.record.with(|record| {
            record.upload = None;
            record.part = 0;
            if let Some(steps) = &mut record.steps {
                steps[index].size = entry.size;
                steps[index].revision = entry.revision;
            }
        });
        Ok(())
    }

    /// Deletes the source of a move: only what was copied, as it was copied.
    async fn clear(&self) -> Answer<()> {
        let Record {
            source,
            steps,
            skipped,
            ..
        } = self.record.get();
        let mut kept = skipped > 0;
        // What is in a folder comes after it.
        for step in steps.iter().flatten().rev() {
            let location = below(&source, &step.path);
            if !step.folder {
                match self.client.entry(&location).await {
                    Ok(entry) if entry.revision == step.revision => {}
                    Ok(_) => {
                        kept = true;
                        continue;
                    }
                    Err(problem) if problem.is_missing() => continue,
                    Err(problem) => return Err(problem),
                }
            }
            match self.client.delete(&location).await {
                Ok(()) => {}
                Err(problem) if problem.is_missing() => {}
                Err(problem) if problem.code == "FOLDER_NOT_EMPTY" => kept = true,
                Err(problem) => return Err(problem),
            }
        }
        if kept {
            self.record.with(|record| {
                record.message = Some("Links and what changed meanwhile stayed behind.".to_owned());
            });
        }
        Ok(())
    }
}

type Sender = mpsc::Sender<std::io::Result<Bytes>>;

fn channel() -> (Sender, Body) {
    let (sender, mut parts) = mpsc::channel(4);
    let parts = stream::poll_fn(move |context| parts.poll_recv(context));
    (sender, Body::from_stream(parts))
}

/// The source, read once from start to end and cut into the bodies of several requests.
struct Content {
    stream: BodyDataStream,
    rest: Bytes,
    record: Shared,
}

impl Content {
    fn new(stream: BodyDataStream, record: Shared) -> Self {
        Self {
            stream,
            rest: Bytes::new(),
            record,
        }
    }

    /// Sends the next `length` bytes.
    async fn send(&mut self, length: u64, sender: Sender) -> Answer<()> {
        let mut left = length;
        while left > 0 {
            if self.rest.is_empty() {
                self.rest = match self.stream.next().await {
                    Some(Ok(bytes)) => bytes,
                    Some(Err(error)) => {
                        let _gone = sender.send(Err(unreadable(&error))).await;
                        return Err(broken_off());
                    }
                    None => {
                        let short = std::io::ErrorKind::UnexpectedEof;
                        let _gone = sender.send(Err(short.into())).await;
                        return Err(broken_off());
                    }
                };
                continue;
            }
            let most = usize::try_from(left).unwrap_or(usize::MAX);
            let bytes = self.rest.split_to(most.min(self.rest.len()));
            let count = bytes.len() as u64;
            if sender.send(Ok(bytes)).await.is_err() {
                // The other end answers why.
                return Ok(());
            }
            left -= count;
            self.record.with(|record| record.part += count);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use axum::Router;
    use axum::http::StatusCode;
    use axum::routing::{head, post};
    use fileso_contracts::StartTransferRequest;
    use futures_util::FutureExt;

    use super::*;

    fn location(path: &str) -> LocationDto {
        LocationDto {
            device: None,
            share: "main".to_owned(),
            path: path.to_owned(),
        }
    }

    #[tokio::test]
    async fn finishes_an_upload_that_only_lacks_its_name() {
        let blocked = head(async || StatusCode::UNPROCESSABLE_ENTITY);
        let router = Router::new()
            .route("/uploads/known", blocked)
            .route("/uploads/known/finish", post(async || StatusCode::OK));
        let mut record = Record::new(
            1,
            StartTransferRequest {
                source: location("a"),
                target: location("b"),
                moves: false,
                overwrite: false,
            },
        );
        record.upload = Some("known".to_owned());
        record.steps = Some(vec![Step {
            path: String::new(),
            folder: false,
            size: 5,
            revision: "1".to_owned(),
            done: false,
        }]);
        let record = Shared::new(record);
        let save = || async {}.boxed();
        let work = Work {
            client: &Client::new(router, ""),
            record: &record,
            save: &save,
        };
        work.run().await.expect("nothing left to send");
        assert_eq!(record.get().sent(), 5);
    }
}
