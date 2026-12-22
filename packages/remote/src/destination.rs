use std::fmt;
use std::sync::Arc;

use rustls::RootCertStore;

use crate::ftp::Ftp;
use crate::http::WebAddress;
use crate::remote::{Outcome, Remote};
use crate::sftp::Sftp;
use crate::smb::Smb;
use crate::trust::Trust;
use crate::webdav::WebDav;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Protocol {
    Smb {
        share: String,
    },
    Sftp,
    /// `encrypted` insists on TLS (`AUTH TLS`).
    Ftp {
        encrypted: bool,
    },
    WebDav {
        address: WebAddress,
    },
}

/// A server and how to sign in there.
#[derive(Clone)]
pub struct Destination {
    pub protocol: Protocol,
    pub host: String,
    pub port: u16,
    /// Where to start. Empty for the folder the server puts the user in.
    pub folder: String,
    pub user: String,
    pub password: String,
    /// The fingerprint of the host key or certificate that a person accepted.
    pub fingerprint: Option<String>,
}

impl fmt::Debug for Destination {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Destination")
            .field("protocol", &self.protocol)
            .field("host", &self.host)
            .field("port", &self.port)
            .finish_non_exhaustive()
    }
}

/// Prepares the connection. The first operation opens it.
pub fn connect(destination: Destination, roots: Arc<RootCertStore>) -> Outcome<Arc<dyn Remote>> {
    let trust = |destination: &Destination| Trust::new(destination.fingerprint.clone(), roots);
    Ok(match destination.protocol.clone() {
        Protocol::Smb { share } => Arc::new(Smb::new(destination, share)),
        Protocol::Sftp => Arc::new(Sftp::new(destination)),
        Protocol::Ftp { encrypted } => {
            let tls = encrypted.then(|| trust(&destination));
            Arc::new(Ftp::new(destination, tls)?)
        }
        Protocol::WebDav { address } => {
            let trust = trust(&destination);
            Arc::new(WebDav::new(destination, address, trust)?)
        }
    })
}

/// `path` below `folder`.
pub fn below(folder: &str, path: &str) -> String {
    match (folder.trim_end_matches('/'), path) {
        ("", _) if folder.starts_with('/') => format!("/{path}"),
        ("", _) => path.to_owned(),
        (folder, "") => folder.to_owned(),
        (folder, path) => format!("{folder}/{path}"),
    }
}
