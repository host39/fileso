//! The rsauth adapter: works out who asks for files, and answers rsauth's errors with the shared
//! error body.
//!
//! rsauth's own router and guard cover its account routes. The file routes also admit programs
//! that hold an access token, and neighbors on a network that a share lists, so they use
//! [`Gate`] instead of the guard. It is built on the same rsauth services.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::extract::{ConnectInfo, FromRequestParts, Request, State};
use axum::http::header::{AUTHORIZATION, HOST};
use axum::http::request::Parts;
use axum::http::{HeaderMap, Method};
use axum::middleware::Next;
use axum::response::Response;
use fileso_core::{Caller, FileService};
use rsauth::{AuthError, Role, RsAuth, Scope, bearer, client_ip};

use crate::error_handler::HttpError;

const FORWARDED_FOR: &str = "x-forwarded-for";

/// Decides who a request for files comes from.
#[derive(Clone)]
pub struct Gate {
    auth: RsAuth,
    files: Arc<FileService>,
    /// Host names the server is reached by. See [`Gate::is_known_host`].
    hosts: Arc<[String]>,
}

impl Gate {
    pub fn new(auth: RsAuth, files: Arc<FileService>, hosts: Vec<String>) -> Self {
        Self {
            auth,
            files,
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
    if method.is_safe() {
        Scope::Read
    } else {
        Scope::Write
    }
}

/// Admits a request with a known [`Caller`] and answers any other with `401` or `403`.
pub async fn gate(
    State(gate): State<Gate>,
    mut request: Request,
    next: Next,
) -> Result<Response, HttpError> {
    let caller = match request.headers().get(AUTHORIZATION) {
        Some(header) => {
            let token = header
                .to_str()
                .ok()
                .and_then(bearer)
                .ok_or(AuthError::Unauthorized)?
                .to_owned();
            let scope = needed_scope(request.method());
            gate.owner(&token, scope).await?
        }
        None => gate.neighbor(&request).ok_or(AuthError::Unauthorized)?,
    };
    request.extensions_mut().insert(Identified(caller));
    Ok(next.run(request).await)
}

#[derive(Clone, Copy)]
struct Identified(Caller);

/// The caller of a route behind [`gate`].
#[derive(Clone, Copy, Debug)]
pub struct FileCaller(pub Caller);

impl<S: Send + Sync> FromRequestParts<S> for FileCaller {
    type Rejection = HttpError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<Identified>()
            .map(|Identified(caller)| Self(*caller))
            .ok_or_else(|| AuthError::internal("middleware.gate.missing", "no gate").into())
    }
}

impl From<AuthError> for HttpError {
    fn from(error: AuthError) -> Self {
        Self::Auth(Box::new(rsauth::HttpError::from(error)))
    }
}
