use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::{OwnedMutexGuard, watch};
use uuid::Uuid;

/// Lets one request at a time work on an upload, and the newest one wins. After a phone changes
/// networks, the server can still wait on the dead connection when the phone is already back: the
/// new request must not wait until the old one times out.
#[derive(Clone, Default)]
pub struct Turns {
    slots: Arc<Mutex<HashMap<Uuid, Arc<Slot>>>>,
}

#[derive(Default)]
struct Slot {
    lock: Arc<tokio::sync::Mutex<()>>,
    /// The number of the newest request.
    newest: watch::Sender<u64>,
}

pub struct Turn {
    id: Uuid,
    number: u64,
    slot: Arc<Slot>,
    turns: Turns,
    _guard: OwnedMutexGuard<()>,
}

impl Turns {
    /// Interrupts whoever holds the turn and waits until they have let go.
    pub async fn take(&self, id: Uuid) -> Turn {
        let slot = Arc::clone(self.slots().entry(id).or_default());
        let mut number = 0;
        slot.newest.send_modify(|newest| {
            *newest += 1;
            number = *newest;
        });
        let guard = Arc::clone(&slot.lock).lock_owned().await;
        Turn {
            id,
            number,
            slot,
            turns: self.clone(),
            _guard: guard,
        }
    }

    fn slots(&self) -> std::sync::MutexGuard<'_, HashMap<Uuid, Arc<Slot>>> {
        self.slots.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Turn {
    /// Resolves when a newer request wants the upload.
    pub async fn interrupted(&self) {
        let mut newest = self.slot.newest.subscribe();
        // Cannot fail: `self.slot` holds the sender.
        let _ = newest.wait_for(|newest| *newest > self.number).await;
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        let mut slots = self.turns.slots();
        // Two owners, the map and this turn, mean nobody waits. New ones come in through the map.
        if Arc::strong_count(&self.slot) == 2 {
            slots.remove(&self.id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_newest_request_interrupts_the_others() {
        let turns = Turns::default();
        let id = Uuid::new_v4();
        let old = turns.take(id).await;
        let holder = tokio::spawn(async move {
            old.interrupted().await;
            drop(old);
        });
        let new = turns.take(id).await;
        holder.await.expect("let go");
        let waited =
            tokio::time::timeout(std::time::Duration::from_millis(20), new.interrupted()).await;
        assert!(waited.is_err());
        drop(new);
        assert!(turns.slots().is_empty());
    }
}
