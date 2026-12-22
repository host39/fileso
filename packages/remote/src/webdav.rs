use std::collections::VecDeque;
use std::io;
use std::ops::Range;
use std::sync::Arc;
use std::time::SystemTime;

use async_trait::async_trait;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use bytes::Bytes;
use fileso_core::ByteStream;
use futures_util::{StreamExt, TryStreamExt, stream};
use http_body_util::{BodyExt, BodyStream, Full, Limited, StreamBody};
use hyper::body::{Frame, Incoming};
use hyper::header::{AUTHORIZATION, CONTENT_TYPE, HeaderValue, RANGE};
use hyper::{Method, Request, Response, StatusCode};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use quick_xml::NsReader;
use quick_xml::events::Event;
use quick_xml::name::ResolveResult;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use crate::destination::{Destination, below};
use crate::failure::Failure;
use crate::http::{HttpClient, WebAddress, WebBody};
use crate::remote::{Content, Node, NodeKind, Outcome, Remote, Writer};
use crate::session::{SILENCE, within};
use crate::trust::Trust;

const ESCAPED: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~')
    .remove(b'/');
const MOST_XML: usize = 64 * 1024 * 1024;
const QUESTION: &str = r#"<?xml version="1.0" encoding="utf-8"?><propfind xmlns="DAV:"><prop><resourcetype/><getcontentlength/><getlastmodified/><getetag/><quota-available-bytes/></prop></propfind>"#;

pub struct WebDav {
    client: HttpClient,
    address: WebAddress,
    folder: String,
    authorization: Option<HeaderValue>,
}

impl WebDav {
    pub fn new(destination: Destination, address: WebAddress, trust: Arc<Trust>) -> Outcome<Self> {
        let Destination { user, password, .. } = destination;
        let authorization = if user.is_empty() && password.is_empty() {
            None
        } else {
            let pair = STANDARD.encode(format!("{user}:{password}"));
            let value = HeaderValue::try_from(format!("Basic {pair}"));
            let mut value = value.map_err(|_| Failure::SignIn)?;
            value.set_sensitive(true);
            Some(value)
        };
        Ok(Self {
            client: HttpClient::new(trust)?,
            address,
            folder: destination.folder.trim_matches('/').to_owned(),
            authorization,
        })
    }

    /// The path in a URL. Servers want folders to end with `/`.
    fn target(&self, path: &str, folder: bool) -> String {
        let path = below(&self.folder, path);
        let path = utf8_percent_encode(&path, ESCAPED);
        let end = if folder { "/" } else { "" };
        format!("/{path}{end}").replace("//", "/")
    }

    fn request(&self, method: &str, target: &str) -> Outcome<hyper::http::request::Builder> {
        let method = Method::from_bytes(method.as_bytes()).map_err(Failure::lost)?;
        let mut request = Request::builder()
            .method(method)
            .uri(self.address.join(target)?);
        if let Some(authorization) = &self.authorization {
            request = request.header(AUTHORIZATION, authorization);
        }
        Ok(request)
    }

    async fn send(
        &self,
        request: hyper::http::request::Builder,
        body: WebBody,
    ) -> Outcome<Response<Incoming>> {
        let request = request.body(body).map_err(Failure::lost)?;
        check(self.client.send(request).await?)
    }

    async fn simple(&self, method: &str, target: &str, more: &[(&str, &str)]) -> Outcome<()> {
        let mut request = self.request(method, target)?;
        for (name, value) in more {
            request = request.header(*name, *value);
        }
        let response = self.send(request, empty()).await?;
        // Some of it went wrong, for example a file in a folder that is in use.
        if response.status() == StatusCode::MULTI_STATUS {
            return Err(Failure::Refused("Only a part of it worked.".to_owned()));
        }
        Ok(())
    }

    async fn find(&self, path: &str, depth: &str) -> Outcome<Vec<Found>> {
        let mut folder = depth == "1" || path.is_empty();
        loop {
            let target = self.target(path, folder);
            let request = self
                .request("PROPFIND", &target)?
                .header("depth", depth)
                .header(CONTENT_TYPE, "application/xml");
            let body = Full::from(QUESTION).map_err(|never| match never {});
            let request = request.body(body.boxed_unsync()).map_err(Failure::lost)?;
            let answer = within(SILENCE, self.client.send(request)).await?;
            if answer.status().is_redirection() && !folder {
                folder = true;
                continue;
            }
            let answer = check(answer)?;
            if answer.status() != StatusCode::MULTI_STATUS {
                return Err(Failure::Refused("This is not a WebDAV server.".to_owned()));
            }
            let body = Limited::new(answer.into_body(), MOST_XML).collect();
            let body = async { body.await.map_err(Failure::Lost) };
            let xml = within(SILENCE, body).await?.to_bytes();
            return read(&xml);
        }
    }

    /// `COPY` or `MOVE`.
    async fn transfer(
        &self,
        method: &str,
        source: &str,
        target: &str,
        replace: bool,
    ) -> Outcome<()> {
        let folder = self.stat(source).await?.kind == NodeKind::Folder;
        let destination = self.address.join(&self.target(target, folder))?.to_string();
        let overwrite = if replace { "T" } else { "F" };
        let more = [
            ("destination", destination.as_str()),
            ("overwrite", overwrite),
            ("depth", "infinity"),
        ];
        self.simple(method, &self.target(source, folder), &more)
            .await
    }
}

fn empty() -> WebBody {
    let body = Full::default().map_err(|never| match never {});
    body.boxed_unsync()
}

fn check(response: Response<Incoming>) -> Outcome<Response<Incoming>> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    Err(match status {
        StatusCode::UNAUTHORIZED => Failure::SignIn,
        StatusCode::FORBIDDEN => Failure::Denied,
        // A conflict is a missing folder on the way.
        StatusCode::NOT_FOUND | StatusCode::CONFLICT | StatusCode::GONE => Failure::NotFound,
        StatusCode::PRECONDITION_FAILED => Failure::Exists,
        StatusCode::LOCKED => Failure::Busy,
        StatusCode::INSUFFICIENT_STORAGE => Failure::Full,
        StatusCode::METHOD_NOT_ALLOWED | StatusCode::NOT_IMPLEMENTED => Failure::Unsupported,
        StatusCode::BAD_GATEWAY | StatusCode::SERVICE_UNAVAILABLE | StatusCode::GATEWAY_TIMEOUT => {
            Failure::lost(status.to_string())
        }
        status => Failure::Refused(status.to_string()),
    })
}

/// One answer of a `PROPFIND`.
#[derive(Debug, Default)]
struct Found {
    href: String,
    folder: bool,
    size: u64,
    modified: Option<SystemTime>,
    tag: Option<String>,
    free: Option<u64>,
}

impl Found {
    fn name(&self) -> String {
        let last = self.href.trim_end_matches('/').rsplit('/').next();
        percent_decode_str(last.unwrap_or_default())
            .decode_utf8_lossy()
            .into_owned()
    }

    fn node(self, name: String) -> Node {
        Node {
            name,
            kind: if self.folder {
                NodeKind::Folder
            } else {
                NodeKind::File
            },
            size: self.size,
            modified: self.modified,
            tag: self.tag,
        }
    }
}

fn read(xml: &[u8]) -> Outcome<Vec<Found>> {
    let invalid = || Failure::Refused("The answer is not valid WebDAV.".to_owned());
    let xml = std::str::from_utf8(xml).map_err(|_| invalid())?;
    let mut reader = NsReader::from_str(xml);
    let mut found = Vec::new();
    let (mut current, mut text) = (Found::default(), String::new());
    loop {
        let (space, event) = reader.read_resolved_event().map_err(|_| invalid())?;
        let ours = matches!(space, ResolveResult::Bound(space) if space.as_ref() == "DAV:");
        match event {
            Event::Start(tag) if ours => {
                text.clear();
                match tag.local_name().as_ref() {
                    "response" => current = Found::default(),
                    "collection" => current.folder = true,
                    _ => {}
                }
            }
            Event::Empty(tag) if ours && tag.local_name().as_ref() == "collection" => {
                current.folder = true;
            }
            Event::Text(part) => text.push_str(part.as_ref()),
            Event::GeneralRef(part) => match part.as_ref() {
                "amp" => text.push('&'),
                "lt" => text.push('<'),
                "gt" => text.push('>'),
                "quot" => text.push('"'),
                "apos" => text.push('\''),
                _ => text.extend(part.resolve_char_ref().map_err(|_| invalid())?),
            },
            Event::End(tag) if ours => {
                let value = text.trim();
                // A property the server does not have comes empty, so it changes nothing.
                match tag.local_name().as_ref() {
                    "href" => value.clone_into(&mut current.href),
                    "getcontentlength" => {
                        current.size = value.parse().unwrap_or(current.size);
                    }
                    "getlastmodified" => {
                        let time = jiff::fmt::rfc2822::parse(value).ok();
                        current.modified = time.map(|time| time.timestamp().into());
                    }
                    "getetag" if !value.is_empty() => current.tag = Some(value.to_owned()),
                    "quota-available-bytes" => current.free = value.parse().ok(),
                    "response" => found.push(std::mem::take(&mut current)),
                    _ => {}
                }
                text.clear();
            }
            Event::Eof => return Ok(found),
            _ => {}
        }
    }
}

struct DavContent {
    client: HttpClient,
    request: hyper::http::request::Builder,
}

impl Content for DavContent {
    fn read(self: Box<Self>, range: Range<u64>) -> ByteStream {
        if range.is_empty() {
            return Box::pin(stream::empty());
        }
        let opened = async move {
            let last = range.end - 1;
            let bytes = format!("bytes={}-{last}", range.start);
            let request = self.request.header(RANGE, bytes).body(empty());
            let request = request.map_err(io::Error::other)?;
            let answer = within(SILENCE, self.client.send(request)).await;
            let answer = answer.and_then(check).map_err(io::Error::other)?;
            // The whole file, from a server that cannot start in the middle.
            let skip = if answer.status() == StatusCode::PARTIAL_CONTENT {
                0
            } else {
                range.start
            };
            let frames = BodyStream::new(answer.into_body());
            let frames = frames.map(|frame| frame.map_err(io::Error::other));
            Ok::<_, io::Error>(cut(frames.boxed(), skip, range.end - range.start))
        };
        Box::pin(stream::once(opened).try_flatten())
    }
}

type Frames = stream::BoxStream<'static, io::Result<Frame<Bytes>>>;

/// `length` bytes after the first `skip`, or an error when there are fewer.
fn cut(frames: Frames, skip: u64, length: u64) -> impl stream::Stream<Item = io::Result<Bytes>> {
    let state = (frames, skip, length);
    stream::try_unfold(state, async |(mut frames, mut skip, mut left)| {
        while left > 0 {
            let frame = tokio::time::timeout(SILENCE, frames.next()).await?;
            let frame = frame.ok_or(io::ErrorKind::UnexpectedEof)??;
            let Ok(mut bytes) = frame.into_data() else {
                continue;
            };
            let skipped = skip.min(bytes.len() as u64);
            skip -= skipped;
            bytes = bytes.split_off(usize::try_from(skipped).unwrap_or_default());
            bytes.truncate(usize::try_from(left).unwrap_or(usize::MAX));
            if !bytes.is_empty() {
                left -= bytes.len() as u64;
                return Ok(Some((bytes, (frames, skip, left))));
            }
        }
        Ok(None)
    })
}

struct DavWriter {
    body: Option<mpsc::Sender<io::Result<Frame<Bytes>>>>,
    answer: JoinHandle<Outcome<()>>,
}

impl DavWriter {
    async fn outcome(&mut self) -> Outcome<()> {
        (&mut self.answer).await.map_err(Failure::lost)?
    }
}

#[async_trait]
impl Writer for DavWriter {
    async fn write(&mut self, bytes: Bytes) -> Outcome<()> {
        let sent = match &self.body {
            Some(body) => within(SILENCE, async {
                Ok(body.send(Ok(Frame::data(bytes))).await)
            }),
            None => return Err(Failure::lost("closed")),
        };
        if sent.await?.is_err() {
            // The server answered before it had everything. The answer tells why.
            self.outcome().await?;
            return Err(Failure::lost("The server stopped reading."));
        }
        Ok(())
    }

    async fn sync(&mut self) -> Outcome<()> {
        Ok(())
    }

    async fn finish(mut self: Box<Self>) -> Outcome<()> {
        self.body = None;
        within(10 * SILENCE, self.outcome()).await
    }
}

impl Drop for DavWriter {
    fn drop(&mut self) {
        if let Some(body) = &self.body {
            // Otherwise the server would take the part for the whole.
            let _broken = body.try_send(Err(io::ErrorKind::ConnectionAborted.into()));
            self.answer.abort();
        }
    }
}

#[async_trait]
impl Remote for WebDav {
    async fn stat(&self, path: &str) -> Outcome<Node> {
        let name = path.rsplit('/').next().unwrap_or_default();
        let found = self.find(path, "0").await?.pop();
        Ok(found.ok_or(Failure::NotFound)?.node(name.to_owned()))
    }

    async fn list(&self, path: &str) -> Outcome<Vec<Node>> {
        let own = VecDeque::from(self.find(path, "1").await?);
        // The folder itself is among them, under the shortest address.
        let depth = |found: &Found| found.href.trim_end_matches('/').len();
        let folder = own.iter().map(depth).min().unwrap_or_default();
        Ok(own
            .into_iter()
            .filter(|found| depth(found) > folder)
            .map(|found| {
                let name = found.name();
                found.node(name)
            })
            .collect())
    }

    async fn open(&self, path: &str) -> Outcome<(Node, Box<dyn Content>)> {
        let node = self.stat(path).await?;
        if node.kind != NodeKind::File {
            return Err(Failure::WrongKind("file"));
        }
        let content = DavContent {
            client: self.client.clone(),
            request: self.request("GET", &self.target(path, false))?,
        };
        Ok((node, Box::new(content)))
    }

    /// HTTP has no way to go on with an unfinished file.
    fn resumes(&self) -> bool {
        false
    }

    async fn write(&self, path: &str, offset: u64) -> Outcome<Box<dyn Writer>> {
        if offset > 0 {
            return Err(Failure::Unsupported);
        }
        let (body, mut parts) = mpsc::channel(4);
        let parts = stream::poll_fn(move |context| parts.poll_recv(context));
        let request = self.request("PUT", &self.target(path, false))?;
        let request = request.header(CONTENT_TYPE, "application/octet-stream");
        let request = request.body(StreamBody::new(parts).boxed_unsync());
        let request = request.map_err(Failure::lost)?;
        let client = self.client.clone();
        let answer = tokio::spawn(async move {
            check(client.send(request).await?)?;
            Ok(())
        });
        Ok(Box::new(DavWriter {
            body: Some(body),
            answer,
        }))
    }

    async fn create_folder(&self, path: &str) -> Outcome<()> {
        let target = self.target(path, true);
        let created = self.simple("MKCOL", &target, &[]);
        match within(SILENCE, created).await {
            Err(Failure::Unsupported) => Err(Failure::Exists),
            result => result,
        }
    }

    async fn rename(&self, source: &str, target: &str, replace: bool) -> Outcome<()> {
        self.transfer("MOVE", source, target, replace).await
    }

    async fn copy(&self, source: &str, target: &str, replace: bool) -> Outcome<()> {
        self.transfer("COPY", source, target, replace).await
    }

    async fn remove_file(&self, path: &str) -> Outcome<()> {
        let target = self.target(path, false);
        within(SILENCE, self.simple("DELETE", &target, &[])).await
    }

    /// `DELETE` would take everything in it along.
    async fn remove_folder(&self, path: &str) -> Outcome<()> {
        if !self.list(path).await?.is_empty() {
            return Err(Failure::NotEmpty);
        }
        let target = self.target(path, true);
        within(SILENCE, self.simple("DELETE", &target, &[])).await
    }

    async fn free_space(&self, path: &str) -> Outcome<Option<u64>> {
        let found = self.find(path, "0").await?.pop();
        Ok(found.and_then(|found| found.free))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_servers_answer() {
        let xml = br#"<?xml version="1.0"?>
            <D:multistatus xmlns:D="DAV:" xmlns:x="urn:x">
              <D:response><D:href>/dav/</D:href><D:propstat><D:prop>
                <D:resourcetype><D:collection/></D:resourcetype>
                <D:quota-available-bytes>500</D:quota-available-bytes>
              </D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>
              <D:response><D:href>/dav/a%20b&amp;c.txt</D:href><D:propstat><D:prop>
                <D:resourcetype/><D:getcontentlength>12</D:getcontentlength>
                <D:getlastmodified>Sun, 06 Nov 1994 08:49:37 GMT</D:getlastmodified>
                <D:getetag>"ab&#99;"</D:getetag><x:getcontentlength>99</x:getcontentlength>
              </D:prop></D:propstat></D:response>
            </D:multistatus>"#;
        let mut found = read(xml).expect("valid");
        let file = found.pop().expect("file");
        assert_eq!(file.name(), "a b&c.txt");
        assert_eq!((file.folder, file.size), (false, 12));
        assert_eq!(file.tag.as_deref(), Some("\"abc\""));
        let since = file
            .modified
            .and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok());
        assert_eq!(since.map(|since| since.as_secs()), Some(784_111_777));
        let folder = found.pop().expect("folder");
        assert_eq!((folder.folder, folder.free), (true, Some(500)));
    }

    #[tokio::test]
    async fn cuts_a_range_out_of_a_whole_file() {
        let parts = ["abc", "def", "ghi"].map(|part| Ok(Frame::data(Bytes::from(part))));
        let parts: Vec<Bytes> = cut(stream::iter(parts).boxed(), 2, 5)
            .try_collect()
            .await
            .expect("enough bytes");
        assert_eq!(parts.concat(), b"cdefg");
        let short: io::Result<Vec<Bytes>> = cut(stream::empty().boxed(), 0, 1).try_collect().await;
        assert!(short.is_err());
    }
}
