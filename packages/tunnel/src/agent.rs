//! The device's end: connects, serves the shares, and connects again when the connection breaks.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::header::{AUTHORIZATION, CONNECTION, HOST, UPGRADE};
use axum::http::uri::{InvalidUri, Scheme};
use axum::http::{Request, Response, StatusCode, Uri};
use axum::middleware::from_fn;
use axum::{Extension, Router};
use fileso_core::{Caller, DeviceKey, FileService, UploadService};
use fileso_middleware::{
    FileCaller, catch_panics, deadline, method_not_allowed, not_found, request_id, request_logger,
};
use fileso_routes::{FilesState, dav, quick, transfers};
use hyper::body::Incoming;
use hyper::client::conn::http1;
use hyper::server::conn::http2;
use hyper::upgrade::Upgraded;
use hyper_util::rt::{TokioExecutor, TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use rustls::pki_types::{InvalidDnsNameError, ServerName};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use utoipa_axum::router::OpenApiRouter;
use uuid::Uuid;

use crate::{
    CONNECT_PATH, DEVICE_ID_HEADER, PING_EVERY, PING_PATIENCE, PROTOCOL, api_prefix, dav_prefix,
};

/// Time to reach the server and be accepted.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
const FIRST_PAUSE: Duration = Duration::from_secs(1);
const LONGEST_PAUSE: Duration = Duration::from_secs(60);

#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    #[error("tunnel.agent.server.invalid {0}")]
    Address(#[from] InvalidUri),
    #[error("tunnel.agent.server.invalid: expected https://<host>")]
    NotHttp,
    #[error("tunnel.agent.server.invalid {0}")]
    HostName(#[from] InvalidDnsNameError),
    #[error("tunnel.agent.connect.failed {0}")]
    Io(#[from] io::Error),
    #[error("tunnel.agent.connection.failed {0}")]
    Http(#[from] hyper::Error),
    #[error("tunnel.agent.request.invalid {0}")]
    Request(#[from] axum::http::Error),
    #[error("tunnel.agent.connect.timeout")]
    Timeout,
    /// The key is wrong, or the owner removed the device.
    #[error("tunnel.agent.key.refused")]
    KeyRefused,
    #[error("tunnel.agent.connect.refused {0}")]
    Refused(StatusCode),
}

/// The server as the device sees it.
#[derive(Clone, Debug)]
pub struct Server {
    host: String,
    port: u16,
    is_https: bool,
}

impl Server {
    /// Reads `https://host`, with a port if it is not the default.
    pub fn parse(text: &str) -> Result<Self, AgentError> {
        let uri: Uri = text.trim_end_matches('/').parse()?;
        let is_https = uri.scheme() == Some(&Scheme::HTTPS);
        if !(is_https || uri.scheme() == Some(&Scheme::HTTP)) || uri.path() != "/" {
            return Err(AgentError::NotHttp);
        }
        let host = uri.host().ok_or(AgentError::NotHttp)?;
        Ok(Self {
            host: host.trim_matches(['[', ']']).to_owned(),
            port: uri.port_u16().unwrap_or(if is_https { 443 } else { 80 }),
            is_https,
        })
    }

    /// Without it, the key and all files cross the network in readable form.
    pub fn is_https(&self) -> bool {
        self.is_https
    }

    fn authority(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }
}

pub struct Agent {
    pub server: Server,
    pub key: DeviceKey,
    pub tls: Arc<rustls::ClientConfig>,
    pub files: Arc<FileService>,
    pub uploads: Arc<UploadService>,
}

trait Stream: AsyncRead + AsyncWrite + Send + Unpin {}
impl<T: AsyncRead + AsyncWrite + Send + Unpin> Stream for T {}

impl Agent {
    /// Keeps the device connected. Never returns.
    pub async fn run(&self) {
        let mut pause = FIRST_PAUSE;
        loop {
            match self.connect().await {
                Ok((id, stream)) => {
                    tracing::info!(device = %id, "tunnel.agent.connected");
                    pause = FIRST_PAUSE;
                    let ended = self.serve(id, stream).await;
                    let error = ended.err().map(|error| error.to_string());
                    tracing::info!(error, "tunnel.agent.disconnected");
                }
                Err(error) => {
                    tracing::warn!(error = %error, "tunnel.agent.connect.failed");
                }
            }
            tokio::time::sleep(pause).await;
            pause = (pause * 2).min(LONGEST_PAUSE);
        }
    }

    async fn connect(&self) -> Result<(Uuid, Upgraded), AgentError> {
        tokio::time::timeout(CONNECT_TIMEOUT, async {
            let stream = self.open().await?;
            let (mut requests, connection) = http1::handshake(TokioIo::new(stream)).await?;
            tokio::spawn(connection.with_upgrades());
            let request = Request::get(CONNECT_PATH)
                .header(HOST, self.server.authority())
                .header(AUTHORIZATION, format!("Bearer {}", self.key.reveal()))
                .header(CONNECTION, "upgrade")
                .header(UPGRADE, PROTOCOL)
                .body(Body::empty())?;
            let response = requests.send_request(request).await?;
            let id = accepted(&response)?;
            Ok((id, hyper::upgrade::on(response).await?))
        })
        .await
        .map_err(|_| AgentError::Timeout)?
    }

    async fn open(&self) -> Result<Box<dyn Stream>, AgentError> {
        let tcp = TcpStream::connect((self.server.host.as_str(), self.server.port)).await?;
        tcp.set_nodelay(true)?;
        if !self.server.is_https {
            return Ok(Box::new(tcp));
        }
        let name = ServerName::try_from(self.server.host.clone())?;
        let tls = TlsConnector::from(Arc::clone(&self.tls));
        Ok(Box::new(tls.connect(name, tcp).await?))
    }

    async fn serve(&self, id: Uuid, stream: Upgraded) -> hyper::Result<()> {
        http2::Builder::new(TokioExecutor::new())
            .timer(TokioTimer::new())
            .keep_alive_interval(PING_EVERY)
            .keep_alive_timeout(PING_PATIENCE)
            .adaptive_window(true)
            .serve_connection(stream, TowerToHyperService::new(self.router(id)))
            .await
    }

    /// The routes of the server, under the paths the server has them for this device.
    fn router(&self, id: Uuid) -> Router {
        let (api, dav) = (api_prefix(id), dav_prefix(id));
        let state = FilesState {
            files: Arc::clone(&self.files),
            uploads: Arc::clone(&self.uploads),
            api: api.as_str().into(),
            dav: dav.into(),
        };
        let json = quick().layer(from_fn(deadline)).merge(transfers());
        let (json, _) = OpenApiRouter::new().nest(&api, json).split_for_parts();
        json.with_state(state.clone())
            .merge(dav::router(state))
            .method_not_allowed_fallback(method_not_allowed)
            .fallback(not_found)
            .layer(catch_panics())
            // The server lets only the owner through.
            .layer(Extension(FileCaller(Caller::Owner)))
            .layer(from_fn(request_logger))
            .layer(from_fn(request_id))
    }
}

/// The id of this device, when the server agreed.
fn accepted(response: &Response<Incoming>) -> Result<Uuid, AgentError> {
    match response.status() {
        StatusCode::SWITCHING_PROTOCOLS => {}
        StatusCode::UNAUTHORIZED => return Err(AgentError::KeyRefused),
        status => return Err(AgentError::Refused(status)),
    }
    let id = response.headers().get(DEVICE_ID_HEADER);
    id.and_then(|id| id.to_str().ok()?.parse().ok())
        .ok_or(AgentError::Refused(StatusCode::SWITCHING_PROTOCOLS))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_address_of_the_server() {
        for (text, authority, is_https) in [
            ("https://files.example.com", "files.example.com:443", true),
            (
                "https://files.example.com:8443/",
                "files.example.com:8443",
                true,
            ),
            ("http://192.168.1.2:3000", "192.168.1.2:3000", false),
            ("http://[fd00::2]", "[fd00::2]:80", false),
        ] {
            let server = Server::parse(text).expect(text);
            assert_eq!(server.authority(), authority);
            assert_eq!(server.is_https(), is_https);
        }
        for text in ["files.example.com", "ftp://a", "https://a/path", ""] {
            assert!(Server::parse(text).is_err(), "{text}");
        }
    }
}
