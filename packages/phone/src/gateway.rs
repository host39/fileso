//! A Fileso server on the network, through the address of the phone. The page cannot ask the
//! server itself: another origin, and possibly a certificate only the app accepts.

use std::io;

use axum::body::{Body, Bytes};
use axum::http::header::{
    ACCEPT, ACCEPT_RANGES, AUTHORIZATION, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH,
    CONTENT_RANGE, CONTENT_TYPE, ETAG, IF_MATCH, IF_NONE_MATCH, IF_RANGE, LAST_MODIFIED, LOCATION,
    RANGE,
};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, Request, Response, StatusCode};
use fileso_contracts::HealthResponse;
use fileso_core::{DomainError, DomainResult};
use fileso_remote::{HttpClient, Outcome, WebAddress};
use http_body_util::{BodyExt, Limited};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::connections::about;

/// Everything else stays: cookies of the page are not for the server, and the other way around.
const REQUEST: [HeaderName; 13] = [
    ACCEPT,
    AUTHORIZATION,
    CONTENT_LENGTH,
    CONTENT_TYPE,
    IF_MATCH,
    IF_NONE_MATCH,
    IF_RANGE,
    RANGE,
    HeaderName::from_static("tus-resumable"),
    HeaderName::from_static("upload-length"),
    HeaderName::from_static("upload-metadata"),
    HeaderName::from_static("upload-offset"),
    HeaderName::from_static("x-request-id"),
];
const RESPONSE: [HeaderName; 14] = [
    ACCEPT_RANGES,
    CACHE_CONTROL,
    CONTENT_DISPOSITION,
    CONTENT_LENGTH,
    CONTENT_RANGE,
    CONTENT_TYPE,
    ETAG,
    LAST_MODIFIED,
    LOCATION,
    HeaderName::from_static("tus-resumable"),
    HeaderName::from_static("upload-expires"),
    HeaderName::from_static("upload-length"),
    HeaderName::from_static("upload-offset"),
    HeaderName::from_static("x-request-id"),
];
const MOST_JSON: usize = 1024 * 1024;

#[derive(Clone)]
pub struct Gateway {
    client: HttpClient,
    address: WebAddress,
    token: Option<HeaderValue>,
}

impl Gateway {
    pub fn new(client: HttpClient, address: WebAddress, token: Option<&str>) -> DomainResult<Self> {
        let token = token.map(|token| {
            let mut value = HeaderValue::try_from(format!("Bearer {token}"))
                .map_err(|_| DomainError::validation("This is not an access token."))?;
            value.set_sensitive(true);
            DomainResult::Ok(value)
        });
        Ok(Self {
            client,
            address,
            token: token.transpose()?,
        })
    }

    /// Sends `request` on to `path` of the server, with its answer coming back.
    pub async fn forward(&self, path: &str, request: Request<Body>) -> Outcome<Response<Body>> {
        let (parts, body) = request.into_parts();
        let body = body.map_err(io::Error::other).boxed_unsync();
        let mut sent = Request::new(body);
        *sent.method_mut() = parts.method;
        *sent.uri_mut() = self.address.join(path)?;
        *sent.headers_mut() = only(&parts.headers, &REQUEST);
        if let Some(token) = &self.token {
            // While someone signs in, the page has a session of its own.
            let headers = sent.headers_mut();
            headers
                .entry(AUTHORIZATION)
                .or_insert_with(|| token.clone());
        }
        let (parts, body) = self.client.send(sent).await?.into_parts();
        let mut answer = Response::new(Body::new(body));
        *answer.status_mut() = parts.status;
        *answer.headers_mut() = only(&parts.headers, &RESPONSE);
        Ok(answer)
    }

    /// Fails unless a Fileso answers, and with a token, accepts it.
    pub async fn check(&self) -> DomainResult<()> {
        let health = self.call::<HealthResponse>(Method::GET, "/health", None::<&()>);
        match health.await {
            Ok(_) => {}
            Err(error) if error.code().starts_with("REMOTE_") => return Err(error),
            Err(_) => {
                return Err(DomainError::business_rule(
                    "There is no Fileso server at this address.",
                    "NOT_A_FILESO_SERVER",
                ));
            }
        }
        if self.token.is_some() {
            let shares = self.call::<serde_json::Value>(Method::GET, "/api/shares", None::<&()>);
            shares.await?;
        }
        Ok(())
    }

    pub async fn call<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<&impl Serialize>,
    ) -> DomainResult<T> {
        let bytes = body.map(serde_json::to_vec).transpose();
        let bytes = bytes.map_err(|error| failed(error.into()))?;
        let answer = self.ask(method, path, bytes.unwrap_or_default()).await?;
        serde_json::from_slice(&answer).map_err(|error| failed(error.into()))
    }

    pub async fn delete(&self, path: &str) -> DomainResult<()> {
        self.ask(Method::DELETE, path, Vec::new()).await?;
        Ok(())
    }

    async fn ask(&self, method: Method, path: &str, body: Vec<u8>) -> DomainResult<Bytes> {
        let request = Request::builder()
            .method(method)
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .map_err(|error| failed(error.into()))?;
        let answer = self.forward(path, request).await.map_err(about)?;
        let status = answer.status();
        if matches!(status, StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) {
            return Err(DomainError::business_rule(
                "The server does not accept this sign-in. It takes an administrator.",
                "REMOTE_SIGN_IN_FAILED",
            ));
        }
        let body = Limited::new(answer.into_body(), MOST_JSON).collect().await;
        if !status.is_success() {
            return Err(DomainError::business_rule(
                format!("The server answered with status {status}."),
                "SERVER_REFUSED",
            ));
        }
        Ok(body.map_err(failed)?.to_bytes())
    }
}

fn failed(error: axum::BoxError) -> DomainError {
    DomainError::internal("phone.gateway.failed", error)
}

fn only(headers: &HeaderMap, names: &[HeaderName]) -> HeaderMap {
    names
        .iter()
        .filter_map(|name| Some((name.clone(), headers.get(name)?.clone())))
        .collect()
}
