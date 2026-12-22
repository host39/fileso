//! Files on other machines, as the same kind of store as a local disk.
//!
//! Each protocol implements [`Remote`], a handful of operations on one path at a time.
//! [`RemoteStore`] builds the [`FileStore`](fileso_core::FileStore) and
//! [`PartStore`](fileso_core::PartStore) of the core on top, so every route works for them too.

mod destination;
mod failure;
mod ftp;
mod http;
mod remote;
mod session;
mod sftp;
mod smb;
mod store;
mod trust;
mod webdav;

pub use crate::destination::{Destination, Protocol, connect};
pub use crate::failure::{Failure, Identity};
pub use crate::http::{HttpClient, WebAddress};
pub use crate::remote::{Content, Node, NodeKind, Outcome, Remote, Writer};
pub use crate::store::RemoteStore;
pub use crate::trust::{Trust, roots};
