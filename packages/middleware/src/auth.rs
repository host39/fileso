//! The rsauth adapter: works out who asks for files, and answers rsauth's errors with the shared
//! error body.
//!
//! rsauth's own router and guard cover its account routes. The file routes also admit programs
//! that hold an access token, and neighbors on a network that a share lists, so they use
//! [`Gate`] instead of the guard. It is built on the same rsauth services.

use std::future::{poll_fn, ready};
use std::net::{IpAddr, SocketAddr};
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll};
use std::time::Duration;

use axum::body::{Body, BodyDataStream, Bytes};
use axum::extract::{ConnectInfo, OriginalUri, Request, State};
use axum::http::header::{AUTHORIZATION, HOST, WWW_AUTHENTICATE};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::Response;
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use fileso_core::{Caller, FileService};
use futures_core::Stream;
use futures_util::{StreamExt, stream};
use rsauth::{AuthError, Role, RsAuth, Scope, bearer, client_ip};

use crate::caller::FileCaller;
use crate::error_handler::HttpError;
use crate::tickets::Tickets;

const FORWARDED_FOR: &str = "x-forwarded-for";

/// Decides who a request for files comes from.
#[derive(Clone)]
pub struct Gate {
    auth: RsAuth,
    files: Arc<FileService>,
    tickets: Tickets,
    /// Host names the server is reached by. See [`Gate::is_known_host`].
    hosts: Arc<[String]>,
}

impl Gate {
    pub fn new(
        auth: RsAuth,
        files: Arc<FileService>,
        tickets: Tickets,
        hosts: Vec<String>,
    ) -> Self {
        Self {
            auth,
            files,
            tickets,
            hosts: hosts.into(),
        }
    }

    /// A signed-in administrator, or a program with an access token of one.
    async fn owner(&self, token: &str, scope: Scope) -> Result<Caller, AuthError> {
        let principal = match self.auth.service().identify(token).await {
            Err(AuthError::Unauthorized) => {
                let tokens = self.auth.access_tokens().ok_or(AuthError::Unauthorized)?;
                tokens.verify(token, scope).await?
            }
            result => result?,
        };
        if principal.pending {
            return Err(AuthError::AccountPending);
        }
        principal.require(Role::Administrator)?;
        Ok(Caller::Owner)
    }

    /// The token behind a link that carries a ticket.
    fn ticket(&self, request: &Request) -> Option<String> {
        if !matches!(*request.method(), Method::GET | Method::HEAD) {
            return None;
        }
        // Nesting takes the prefix off the address of the request.
        let original = request.extensions().get::<OriginalUri>();
        let uri = original.map_or(request.uri(), |OriginalUri(uri)| uri);
        self.tickets.token(uri.path_and_query()?.as_str())
    }

    /// Someone on a network that at least one share is open to.
    fn neighbor(&self, request: &Request) -> Option<Caller> {
        let headers = request.headers();
        let caller = Caller::Network(self.address(request)?);
        (self.is_known_host(headers) && !self.files.shares(caller).is_empty()).then_some(caller)
    }

    /// The client's own address. `None` when a proxy sent the request and this server cannot tell
    /// for whom: the address of the proxy must not open a share to everyone behind it.
    fn address(&self, request: &Request) -> Option<IpAddr> {
        let ConnectInfo(peer) = request.extensions().get::<ConnectInfo<SocketAddr>>()?;
        let peer = peer.ip().to_canonical();
        let proxies = self.auth.config().trusted_proxies();
        let forwarded = request.headers().get_all(FORWARDED_FOR);
        let client = client_ip(
            Some(peer),
            forwarded.iter().filter_map(|value| value.to_str().ok()),
            proxies,
        )?;
        let is_proxied =
            forwarded.iter().next().is_some() || proxies.iter().any(|range| range.contains(peer));
        (client != peer || !is_proxied).then_some(client)
    }

    /// A web page on the internet can point its own host name at this server's private address and
    /// then read answers in the visitor's browser (DNS rebinding). The `Host` header still names
    /// the page, so a neighbor must use an address, `localhost` or a configured name.
    fn is_known_host(&self, headers: &HeaderMap) -> bool {
        let Some(host) = headers.get(HOST).and_then(|value| value.to_str().ok()) else {
            return false;
        };
        let name = host
            .rsplit_once(':')
            .filter(|(_, port)| port.bytes().all(|byte| byte.is_ascii_digit()))
            .map_or(host, |(name, _)| name);
        let address = name.trim_start_matches('[').trim_end_matches(']');
        address.parse::<IpAddr>().is_ok()
            || name.eq_ignore_ascii_case("localhost")
            || self
                .hosts
                .iter()
                .any(|known| known.eq_ignore_ascii_case(name))
    }
}

/// Access tokens hold `read`, `write` or both.
fn needed_scope(method: &Method) -> Scope {
    if method.is_safe() || method.as_str() == "PROPFIND" {
        Scope::Read
    } else {
        Scope::Write
    }
}

/// Admits a request with a known [`Caller`] and answers any other with `401` or `403`. A change
/// also needs the caller to be admitted still when its whole body has arrived: a client can hold
/// the body back for as long as it likes.
pub async fn gate(
    State(gate): State<Gate>,
    mut request: Request,
    next: Next,
) -> Result<Response, HttpError> {
    let refused = Refused::default();
    let caller = match request.headers().get(AUTHORIZATION) {
        Some(header) => {
            let token = header
                .to_str()
                .ok()
                .and_then(bearer)
                .ok_or(AuthError::Unauthorized)?
                .to_owned();
            let scope = needed_scope(request.method());
            let caller = gate.owner(&token, scope).await?;
            if scope == Scope::Write {
                request = check_again(request, gate, token, Arc::clone(&refused));
            }
            caller
        }
        None => match gate.ticket(&request) {
            Some(token) => gate.owner(&token, Scope::Read).await?,
            None => gate.neighbor(&request).ok_or(AuthError::Unauthorized)?,
        },
    };
    request.extensions_mut().insert(FileCaller(caller));
    let response = next.run(request).await;
    let refused = refused
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    refused.map_or(Ok(response), |error| Err(error.into()))
}

/// Why a body did not end well.
type Refused = Arc<Mutex<Option<AuthError>>>;

/// Lets the body end only while `token` still opens the files. Otherwise the body breaks off, so
/// that nothing is stored, and `refused` holds the reason.
fn check_again(request: Request, gate: Gate, token: String, refused: Refused) -> Request {
    let (parts, body) = request.into_parts();
    let check = async move {
        let error = gate.owner(&token, Scope::Write).await.err()?;
        let broken = axum::Error::new(error.to_string());
        *refused.lock().unwrap_or_else(PoisonError::into_inner) = Some(error);
        Some(Err(broken))
    };
    let check = stream::once(check).filter_map(ready);
    let body = Body::from_stream(body.into_data_stream().chain(check));
    Request::from_parts(parts, body)
}

/// Lets programs that only know a user name and a password in front of [`gate`]: an access token is
/// the password, and the name does not matter.
pub async fn basic_auth(request: Request, next: Next) -> Response {
    let (mut request, body) = keep_body(request);
    let header = request.headers().get(AUTHORIZATION);
    let token = header
        .and_then(|value| value.to_str().ok())
        .and_then(password);
    if let Some(token) = token
        && let Ok(value) = HeaderValue::from_str(&format!("Bearer {token}"))
    {
        request.headers_mut().insert(AUTHORIZATION, value);
    }
    let mut response = next.run(request).await;
    if response.status() == StatusCode::UNAUTHORIZED {
        // KDE sends a whole file before it reads the answer, and takes a closed connection for a
        // broken server instead of asking for the password.
        let rest = poll_fn(|context| body.poll_all(context));
        let _ = tokio::time::timeout(LINGER, rest).await;
        // Without it, file managers do not ask for a password.
        response.headers_mut().insert(
            WWW_AUTHENTICATE,
            HeaderValue::from_static("Basic realm=\"Fileso\", charset=\"UTF-8\""),
        );
    }
    response
}

/// How long a refused request may go on sending its body.
const LINGER: Duration = Duration::from_secs(30);

/// A request body that can still be read when the handler has dropped its request.
#[derive(Clone)]
struct KeptBody(Arc<Mutex<BodyDataStream>>);

fn keep_body(request: Request) -> (Request, KeptBody) {
    let (parts, body) = request.into_parts();
    let body = KeptBody(Arc::new(Mutex::new(body.into_data_stream())));
    let request = Request::from_parts(parts, Body::from_stream(body.clone()));
    (request, body)
}

impl KeptBody {
    fn poll_all(&self, context: &mut Context<'_>) -> Poll<()> {
        let mut body = self.clone();
        loop {
            match Pin::new(&mut body).poll_next(context) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(None | Some(Err(_))) => return Poll::Ready(()),
                Poll::Ready(Some(Ok(_))) => {}
            }
        }
    }
}

impl Stream for KeptBody {
    type Item = Result<Bytes, axum::Error>;

    fn poll_next(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let mut body = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        Pin::new(&mut *body).poll_next(context)
    }
}

fn password(header: &str) -> Option<String> {
    let (scheme, credentials) = header.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("basic") {
        return None;
    }
    let decoded = BASE64_STANDARD.decode(credentials.trim()).ok()?;
    let (_, password) = std::str::from_utf8(&decoded).ok()?.split_once(':')?;
    Some(password.to_owned())
}

impl From<AuthError> for HttpError {
    fn from(error: AuthError) -> Self {
        Self::Auth(Box::new(rsauth::HttpError::from(error)))
    }
}
