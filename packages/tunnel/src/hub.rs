use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::body::Body;
use axum::http::{Request, Response, StatusCode, Uri};
use hyper::client::conn::http2::{self, SendRequest};
use hyper::upgrade::Upgraded;
use hyper_util::rt::{TokioExecutor, TokioTimer};
use tokio::sync::oneshot;
use uuid::Uuid;

use crate::headers::{request_headers, response_headers};
use crate::{PING_EVERY, PING_PATIENCE};

/// The server's end of all device connections.
#[derive(Clone, Default)]
pub struct Hub {
    lines: Arc<Mutex<HashMap<Uuid, Line>>>,
}

struct Line {
    /// Tells this connection from a later one of the same device.
    number: Uuid,
    requests: SendRequest<Body>,
    /// Closes the connection when dropped.
    _open: oneshot::Sender<()>,
}

/// The device is not connected, or its connection broke before it answered.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Offline;

impl Hub {
    /// Makes the device reachable through `stream` and closes an older connection of it. The
    /// future in the result carries the connection until either side closes it.
    pub async fn attach(
        &self,
        id: Uuid,
        stream: Upgraded,
    ) -> hyper::Result<impl Future<Output = hyper::Result<()>> + use<>> {
        let (requests, connection) = http2::Builder::new(TokioExecutor::new())
            .timer(TokioTimer::new())
            .keep_alive_interval(PING_EVERY)
            .keep_alive_timeout(PING_PATIENCE)
            .keep_alive_while_idle(true)
            .adaptive_window(true)
            .handshake(stream)
            .await?;
        let number = Uuid::new_v4();
        let (open, closed) = oneshot::channel();
        let line = Line {
            number,
            requests,
            _open: open,
        };
        self.lines().insert(id, line);
        let hub = self.clone();
        Ok(async move {
            let result = tokio::select! {
                result = connection => result,
                _ = closed => Ok(()),
            };
            let mut lines = hub.lines();
            if lines.get(&id).is_some_and(|line| line.number == number) {
                lines.remove(&id);
            }
            drop(lines);
            result
        })
    }

    /// Closes the connection of a device.
    pub fn detach(&self, id: Uuid) {
        self.lines().remove(&id);
    }

    pub fn is_online(&self, id: Uuid) -> bool {
        self.lines().contains_key(&id)
    }

    /// Sends a request to the device, with the path it has. Bodies stream both ways.
    pub async fn forward(
        &self,
        id: Uuid,
        request: Request<Body>,
    ) -> Result<Response<Body>, Offline> {
        let mut requests = self
            .lines()
            .get(&id)
            .map(|line| line.requests.clone())
            .ok_or(Offline)?;
        let (parts, body) = request.into_parts();
        let path = parts.uri.path_and_query().map_or("/", |path| path.as_str());
        let mut outgoing = Request::new(body);
        // HTTP/2 wants a host. The device ignores it.
        *outgoing.uri_mut() = Uri::builder()
            .scheme("http")
            .authority("device")
            .path_and_query(path)
            .build()
            .map_err(|_| Offline)?;
        *outgoing.method_mut() = parts.method;
        *outgoing.headers_mut() = request_headers(&parts.headers);

        requests.ready().await.map_err(|_| Offline)?;
        let answer = requests.send_request(outgoing).await.map_err(|error| {
            tracing::debug!(device = %id, error = %error, "tunnel.request.failed");
            Offline
        })?;
        let (parts, body) = answer.into_parts();
        // Only the server decides who is signed in: this answer would end the owner's session.
        if parts.status == StatusCode::UNAUTHORIZED {
            return Err(Offline);
        }
        let mut response = Response::new(Body::new(body));
        *response.status_mut() = parts.status;
        *response.headers_mut() = response_headers(&parts.headers);
        Ok(response)
    }

    fn lines(&self) -> MutexGuard<'_, HashMap<Uuid, Line>> {
        self.lines.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
