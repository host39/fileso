//! Connections that are kept for the next operation.

use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::net::TcpStream;
use tokio::sync::Mutex;

use crate::failure::Failure;
use crate::remote::Outcome;

/// Connecting and signing in.
pub const CONNECT: Duration = Duration::from_secs(15);
/// How long a server may be silent.
pub const SILENCE: Duration = Duration::from_secs(30);
/// Phones change networks and routers forget connections, without telling either end.
pub const IDLE: Duration = Duration::from_secs(60);

/// Gives up on `work` when the server does not answer in time.
pub async fn within<T>(limit: Duration, work: impl Future<Output = Outcome<T>>) -> Outcome<T> {
    tokio::time::timeout(limit, work)
        .await
        .unwrap_or_else(|elapsed| Err(Failure::lost(elapsed)))
}

pub async fn dial(host: &str, port: u16) -> Outcome<TcpStream> {
    let connected = tokio::time::timeout(CONNECT, TcpStream::connect((host, port))).await;
    let stream = connected
        .map_err(Failure::unreachable)?
        .map_err(Failure::unreachable)?;
    stream.set_nodelay(true).map_err(Failure::unreachable)?;
    Ok(stream)
}

/// One connection that carries many operations at once.
pub struct Shared<T> {
    current: Mutex<Option<(Arc<T>, Instant)>>,
}

impl<T> Shared<T> {
    pub fn new() -> Self {
        Self {
            current: Mutex::new(None),
        }
    }

    /// The connection, and whether it is new.
    async fn get<F>(&self, connect: impl FnOnce() -> F) -> Outcome<(Arc<T>, bool)>
    where
        F: Future<Output = Outcome<T>>,
    {
        let mut current = self.current.lock().await;
        let kept = current.take().filter(|(_, used)| used.elapsed() < IDLE);
        let fresh = kept.is_none();
        let session = match kept {
            Some((session, _)) => session,
            None => Arc::new(connect().await?),
        };
        *current = Some((session.clone(), Instant::now()));
        Ok((session, fresh))
    }

    async fn forget(&self, broken: &Arc<T>) {
        let mut current = self.current.lock().await;
        if matches!(&*current, Some((session, _)) if Arc::ptr_eq(session, broken)) {
            *current = None;
        }
    }

    /// Runs `work`, on a new connection when the kept one turns out to be dead. `again` tells
    /// whether doing the work twice does no harm.
    pub async fn run<R, C, F>(
        &self,
        again: bool,
        connect: impl Fn() -> C,
        work: impl Fn(Arc<T>) -> F,
    ) -> Outcome<R>
    where
        C: Future<Output = Outcome<T>>,
        F: Future<Output = Outcome<R>>,
    {
        loop {
            let (session, fresh) = self.get(&connect).await?;
            let result = within(SILENCE, work(session.clone())).await;
            if !matches!(result, Err(Failure::Lost(_))) {
                return result;
            }
            self.forget(&session).await;
            if fresh || !again {
                return result;
            }
        }
    }
}
