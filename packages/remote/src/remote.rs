use std::ops::Range;
use std::time::SystemTime;

use async_trait::async_trait;
use bytes::Bytes;
use fileso_core::ByteStream;

use crate::failure::Failure;

pub type Outcome<T> = Result<T, Failure>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NodeKind {
    File,
    Folder,
    /// Its target is unknown. [`Remote::stat`] follows it.
    Link,
    Other,
}

/// A file or folder on a server.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Node {
    pub name: String,
    pub kind: NodeKind,
    pub size: u64,
    pub modified: Option<SystemTime>,
    /// What the server itself calls this version of the content.
    pub tag: Option<String>,
}

/// A file opened for reading.
pub trait Content: Send {
    fn read(self: Box<Self>, range: Range<u64>) -> ByteStream;
}

/// A file opened for writing. Dropping it keeps what arrived.
#[async_trait]
pub trait Writer: Send {
    async fn write(&mut self, bytes: Bytes) -> Outcome<()>;

    /// Returns once the server has everything written so far.
    async fn sync(&mut self) -> Outcome<()>;

    async fn finish(self: Box<Self>) -> Outcome<()>;
}

/// What a protocol can do. Paths are names joined with `/`, empty for the folder the connection
/// starts at.
#[async_trait]
pub trait Remote: Send + Sync {
    /// Follows links.
    async fn stat(&self, path: &str) -> Outcome<Node>;

    /// In any order, without `.` and `..`.
    async fn list(&self, path: &str) -> Outcome<Vec<Node>>;

    async fn open(&self, path: &str) -> Outcome<(Node, Box<dyn Content>)>;

    /// Writes from `offset` on. `0` creates the file or empties it, anything else needs a file
    /// that has at least that many bytes.
    async fn write(&self, path: &str, offset: u64) -> Outcome<Box<dyn Writer>>;

    /// Whether [`Remote::write`] can go on in the middle of a file.
    fn resumes(&self) -> bool {
        true
    }

    async fn create_folder(&self, path: &str) -> Outcome<()>;

    /// `replace` allows a file at `target`. A server that cannot replace it in one step refuses,
    /// and leaves both files as they are.
    async fn rename(&self, source: &str, target: &str, replace: bool) -> Outcome<()>;

    /// Copies on the server, a folder with everything in it.
    async fn copy(&self, _source: &str, _target: &str, _replace: bool) -> Outcome<()> {
        Err(Failure::Unsupported)
    }

    /// Also for a link, which leaves its target alone.
    async fn remove_file(&self, path: &str) -> Outcome<()>;

    /// Only an empty one.
    async fn remove_folder(&self, path: &str) -> Outcome<()>;

    /// `None` when the server does not tell.
    async fn free_space(&self, _path: &str) -> Outcome<Option<u64>> {
        Ok(None)
    }
}
