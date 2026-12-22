use std::fmt;
use std::io;
use std::sync::Arc;

use bytes::Bytes;
use http_body_util::combinators::UnsyncBoxBody;
use hyper::body::Incoming;
use hyper::http::uri::{Authority, PathAndQuery, Scheme};
use hyper::{Request, Response, Uri};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::{TokioExecutor, TokioTimer};

use crate::failure::Failure;
use crate::remote::Outcome;
use crate::session::{CONNECT, IDLE};
use crate::trust::Trust;

/// `https://` or `http://`, a host, and optionally a port and a path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WebAddress {
    scheme: Scheme,
    authority: Authority,
    /// Without a `/` at the end.
    path: String,
}

impl WebAddress {
    pub fn parse(text: &str) -> Option<Self> {
        let uri: Uri = text.trim().parse().ok()?;
        let scheme = uri.scheme()?.clone();
        let authority = uri.authority()?.clone();
        let web = scheme == Scheme::HTTPS || scheme == Scheme::HTTP;
        let plain = !authority.as_str().contains('@') && uri.query().is_none();
        (web && plain && !authority.host().is_empty()).then(|| Self {
            scheme,
            authority,
            path: uri.path().trim_end_matches('/').to_owned(),
        })
    }

    pub fn host(&self) -> &str {
        self.authority.host()
    }

    pub fn is_encrypted(&self) -> bool {
        self.scheme == Scheme::HTTPS
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    /// `path` starts with `/`, is percent-encoded, and may have a query.
    pub fn join(&self, path: &str) -> Outcome<Uri> {
        let path = PathAndQuery::try_from(format!("{}{path}", self.path));
        Uri::builder()
            .scheme(self.scheme.clone())
            .authority(self.authority.clone())
            .path_and_query(path.map_err(|_| Failure::BadName)?)
            .build()
            .map_err(|_| Failure::BadName)
    }
}

impl fmt::Display for WebAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}://{}{}",
            self.scheme, self.authority, self.path
        )
    }
}

pub type WebBody = UnsyncBoxBody<Bytes, io::Error>;

/// Talks to one server. It never follows a redirect, which could lead the password elsewhere.
#[derive(Clone)]
pub struct HttpClient {
    client: Client<HttpsConnector<HttpConnector>, WebBody>,
    trust: Arc<Trust>,
}

impl HttpClient {
    pub fn new(trust: Arc<Trust>) -> Outcome<Self> {
        let mut http = HttpConnector::new();
        http.enforce_http(false);
        http.set_nodelay(true);
        http.set_connect_timeout(Some(CONNECT));
        let connector = HttpsConnectorBuilder::new()
            .with_tls_config(trust.config()?)
            .https_or_http()
            .enable_http1()
            .wrap_connector(http);
        let client = Client::builder(TokioExecutor::new())
            .pool_idle_timeout(IDLE)
            .pool_timer(TokioTimer::new())
            .build(connector);
        Ok(Self { client, trust })
    }

    pub async fn send(&self, request: Request<WebBody>) -> Outcome<Response<Incoming>> {
        self.client.request(request).await.map_err(|error| {
            if error.is_connect() {
                self.trust.explain(Failure::unreachable(error))
            } else {
                Failure::lost(error)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_web_addresses() {
        let address = WebAddress::parse(" https://nas.example:8443/dav/ ").expect("address");
        assert_eq!(address.to_string(), "https://nas.example:8443/dav");
        assert_eq!(address.host(), "nas.example");
        assert!(address.is_encrypted());
        let joined = address.join("/a%20b").expect("joined");
        assert_eq!(joined, "https://nas.example:8443/dav/a%20b");
        for text in [
            "",
            "nas",
            "ftp://nas",
            "https://",
            "https://me:pw@nas",
            "https://nas/?a=b",
        ] {
            assert_eq!(WebAddress::parse(text), None, "{text}");
        }
    }
}
