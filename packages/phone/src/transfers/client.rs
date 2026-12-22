use std::io;

use axum::Router;
use axum::body::{Body, BodyDataStream};
use axum::http::header::{CONTENT_TYPE, ETAG, IF_RANGE, LOCATION, RANGE};
use axum::http::{HeaderMap, Method, Request, Response, StatusCode};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use fileso_contracts::{
    CreateFolderRequest, DetailsResponse, EntryDto, ErrorResponse, FinishUploadRequest,
    ListResponse, LocationDto, PlaceDto, TransferRequest,
};
use fileso_routes::files::percent_encode;
use http_body_util::{BodyExt, Limited};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tower::ServiceExt;

const PAGE: usize = 1000;
const MOST_JSON: usize = 16 * 1024 * 1024;

/// Why a request did not work.
#[derive(Debug)]
pub struct Problem {
    pub status: u16,
    pub code: String,
    pub message: String,
}

impl Problem {
    pub fn new(code: &str, message: &str) -> Self {
        Self {
            status: 0,
            code: code.to_owned(),
            message: message.to_owned(),
        }
    }

    /// The same request can work a moment later.
    pub fn is_passing(&self) -> bool {
        matches!(self.status, 408 | 429 | 500..=599)
            || matches!(
                self.code.as_str(),
                "REMOTE_UNREACHABLE" | "REMOTE_LOST" | "DEVICE_OFFLINE" | "UPLOAD_INTERRUPTED"
            )
    }

    pub fn is_missing(&self) -> bool {
        self.status == 404
    }

    /// The answer to [`Client::offset`] has no body, so only the status tells.
    pub fn is_blocked(&self) -> bool {
        self.status == 422
    }
}

pub type Answer<T> = Result<T, Problem>;

/// Speaks the routes of a device, of this phone as well as of any other.
#[derive(Clone)]
pub struct Client {
    router: Router,
    api: String,
}

impl Client {
    pub fn new(router: Router, api: &str) -> Self {
        Self {
            router,
            api: api.to_owned(),
        }
    }

    fn device(&self, device: Option<&str>) -> String {
        let device = device.map(|device| format!("/devices/{device}"));
        format!("{}{}", self.api, device.unwrap_or_default())
    }

    fn url(&self, location: &LocationDto, resource: &str) -> String {
        let LocationDto {
            device,
            share,
            path,
        } = location;
        let (device, path) = (self.device(device.as_deref()), percent_encode(path));
        format!("{device}/shares/{share}/{resource}?path={path}")
    }

    async fn send(
        &self,
        method: Method,
        url: String,
        headers: &[(&str, String)],
        body: Body,
    ) -> Answer<Response<Body>> {
        let mut request = Request::builder().method(method).uri(url);
        for (name, value) in headers {
            request = request.header(*name, value);
        }
        let request = request.body(body);
        let request = request.map_err(|error| Problem::new("INVALID", &error.to_string()))?;
        let answer = self.router.clone().oneshot(request).await;
        let answer = answer.map_err(|never| match never {})?;
        let status = answer.status();
        if status.is_success() {
            return Ok(answer);
        }
        let body = Limited::new(answer.into_body(), MOST_JSON).collect().await;
        let bytes = body.map(|body| body.to_bytes()).unwrap_or_default();
        let known: Option<ErrorResponse> = serde_json::from_slice(&bytes).ok();
        let known = known.unwrap_or_else(|| {
            ErrorResponse::new(format!("The server answered with status {status}."), "")
        });
        Err(Problem {
            status: status.as_u16(),
            code: known.code.unwrap_or_default(),
            message: known.error,
        })
    }

    async fn json<T: DeserializeOwned>(answer: Response<Body>) -> Answer<T> {
        let body = Limited::new(answer.into_body(), MOST_JSON).collect().await;
        let body = body.map_err(|_| broken_off())?.to_bytes();
        serde_json::from_slice(&body)
            .map_err(|_| Problem::new("INVALID", "The answer of the server makes no sense."))
    }

    async fn post(&self, url: String, body: &impl Serialize) -> Answer<Response<Body>> {
        let bytes = serde_json::to_vec(body);
        let bytes = bytes.map_err(|error| Problem::new("INVALID", &error.to_string()))?;
        let headers = [("content-type", "application/json".to_owned())];
        self.send(Method::POST, url, &headers, bytes.into()).await
    }

    pub async fn entry(&self, location: &LocationDto) -> Answer<EntryDto> {
        let url = self.url(location, "entry");
        let answer = self.send(Method::GET, url, &[], Body::empty()).await?;
        Ok(Self::json::<DetailsResponse<_>>(answer).await?.data)
    }

    pub async fn list(&self, folder: &LocationDto) -> Answer<Vec<EntryDto>> {
        let mut found: Vec<EntryDto> = Vec::new();
        loop {
            let page = format!("&limit={PAGE}&offset={}", found.len());
            let url = self.url(folder, "entries") + &page;
            let answer = self.send(Method::GET, url, &[], Body::empty()).await?;
            let ListResponse { items, total } = Self::json(answer).await?;
            let done = items.is_empty();
            found.extend(items);
            if done || found.len() as u64 >= total {
                return Ok(found);
            }
        }
    }

    pub async fn create_folder(&self, folder: &LocationDto) -> Answer<()> {
        let device = self.device(folder.device.as_deref());
        let url = format!("{device}/shares/{}/folders", folder.share);
        let path = folder.path.clone();
        self.post(url, &CreateFolderRequest { path }).await?;
        Ok(())
    }

    /// Only an empty folder.
    pub async fn delete(&self, location: &LocationDto) -> Answer<()> {
        let url = self.url(location, "entry");
        self.send(Method::DELETE, url, &[], Body::empty()).await?;
        Ok(())
    }

    /// Lets the device copy or move on its own. `how` is `copy` or `move`.
    pub async fn within(
        &self,
        how: &str,
        source: &LocationDto,
        target: &LocationDto,
        overwrite: bool,
    ) -> Answer<u64> {
        let url = format!("{}/entries/{how}", self.device(source.device.as_deref()));
        let place = |location: &LocationDto| PlaceDto {
            share: location.share.clone(),
            path: location.path.clone(),
        };
        let request = TransferRequest {
            source: place(source),
            target: place(target),
            overwrite,
        };
        let answer = self.post(url, &request).await?;
        let answer: serde_json::Value = Self::json(answer).await?;
        Ok(answer["data"]["skipped"].as_u64().unwrap_or_default())
    }

    /// The bytes from `offset` on, of the version with `revision`.
    pub async fn content(
        &self,
        file: &LocationDto,
        revision: &str,
        offset: u64,
    ) -> Answer<BodyDataStream> {
        let etag = format!("\"{revision}\"");
        let headers = [
            (RANGE.as_str(), format!("bytes={offset}-")),
            (IF_RANGE.as_str(), etag.clone()),
        ];
        let url = self.url(file, "content");
        let answer = self.send(Method::GET, url, &headers, Body::empty()).await?;
        // A server may answer a range from the start with the whole file.
        let same = answer.status() == StatusCode::PARTIAL_CONTENT
            || (offset == 0 && text(answer.headers(), ETAG.as_str()) == Some(&etag));
        if same {
            Ok(answer.into_body().into_data_stream())
        } else {
            Err(Problem::new(
                CHANGED,
                "The file changed while it was copied.",
            ))
        }
    }

    pub async fn put(&self, target: &LocationDto, overwrite: bool, body: Body) -> Answer<()> {
        let url = format!("{}&overwrite={overwrite}", self.url(target, "content"));
        let headers = [(CONTENT_TYPE.as_str(), "application/octet-stream".to_owned())];
        self.send(Method::PUT, url, &headers, body).await?;
        Ok(())
    }

    /// The id of a new upload.
    pub async fn start(&self, target: &LocationDto, size: u64, overwrite: bool) -> Answer<String> {
        let encode = |value: &str| BASE64_STANDARD.encode(value);
        let mut metadata = format!(
            "share {},path {}",
            encode(&target.share),
            encode(&target.path)
        );
        if overwrite {
            metadata += &format!(",overwrite {}", encode("true"));
        }
        let headers = [
            ("tus-resumable", "1.0.0".to_owned()),
            ("upload-length", size.to_string()),
            ("upload-metadata", metadata),
        ];
        let url = format!("{}/uploads", self.device(target.device.as_deref()));
        let answer = self
            .send(Method::POST, url, &headers, Body::empty())
            .await?;
        let id = text(answer.headers(), LOCATION.as_str())
            .and_then(|location| location.rsplit('/').next())
            .ok_or_else(|| Problem::new("INVALID", "The server did not start an upload."))?;
        Ok(id.to_owned())
    }

    fn upload(&self, device: Option<&str>, id: &str) -> String {
        format!("{}/uploads/{id}", self.device(device))
    }

    /// The next byte to send.
    pub async fn offset(&self, device: Option<&str>, id: &str) -> Answer<u64> {
        let url = self.upload(device, id);
        let headers = [("tus-resumable", "1.0.0".to_owned())];
        let answer = self
            .send(Method::HEAD, url, &headers, Body::empty())
            .await?;
        received(answer.headers())
    }

    /// Returns the next byte to send.
    pub async fn append(
        &self,
        device: Option<&str>,
        id: &str,
        offset: u64,
        part: Body,
    ) -> Answer<u64> {
        let headers = [
            ("tus-resumable", "1.0.0".to_owned()),
            ("upload-offset", offset.to_string()),
            (
                CONTENT_TYPE.as_str(),
                "application/offset+octet-stream".to_owned(),
            ),
        ];
        let url = self.upload(device, id);
        let answer = self.send(Method::PATCH, url, &headers, part).await?;
        received(answer.headers())
    }

    pub async fn finish(&self, target: &LocationDto, id: &str, overwrite: bool) -> Answer<()> {
        let url = self.upload(target.device.as_deref(), id) + "/finish";
        let path = target.path.clone();
        self.post(url, &FinishUploadRequest { path, overwrite })
            .await?;
        Ok(())
    }

    pub async fn cancel(&self, device: Option<&str>, id: &str) -> Answer<()> {
        let url = self.upload(device, id);
        self.send(Method::DELETE, url, &[], Body::empty()).await?;
        Ok(())
    }
}

/// The source is not what it was when the copy started.
pub const CHANGED: &str = "SOURCE_CHANGED";

pub fn broken_off() -> Problem {
    Problem::new("REMOTE_LOST", "The connection broke off.")
}

pub fn unreadable(error: &axum::Error) -> io::Error {
    io::Error::new(io::ErrorKind::ConnectionReset, error.to_string())
}

fn text<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

fn received(headers: &HeaderMap) -> Answer<u64> {
    text(headers, "upload-offset")
        .and_then(|offset| offset.parse().ok())
        .ok_or_else(|| Problem::new("INVALID", "The server did not say how much it has."))
}
