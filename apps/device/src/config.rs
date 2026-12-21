//! Settings from environment variables. See `docs/devices.md`.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

use fileso_core::{DeviceKey, LogLevel};
use fileso_storage::{Shares, SharesError};
use fileso_tunnel::agent::{AgentError, Server};

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("device.config.env.missing {0}")]
    Missing(&'static str),
    #[error("device.config.env.invalid {0}")]
    Invalid(&'static str),
    #[error("device.config.key.unreadable {path}: {source}")]
    KeyFile { path: PathBuf, source: io::Error },
    #[error(transparent)]
    Server(#[from] AgentError),
    #[error(
        "device.config.server.insecure: http:// sends the key and all files in readable form. Use https://, or set ALLOW_HTTP=true on a network you trust"
    )]
    Insecure,
    #[error(transparent)]
    Shares(#[from] SharesError),
    #[error(
        "device.config.shares.networks: 'networks' has no effect on a device, because only the signed-in owner reaches it. Remove it from the shares file"
    )]
    Networks,
}

pub struct Config {
    pub server: Server,
    pub key: DeviceKey,
    pub shares: Shares,
    /// Where unfinished uploads are remembered.
    pub state_dir: PathBuf,
    pub log_level: LogLevel,
}

impl Config {
    pub fn parse(env: &HashMap<String, String>) -> Result<Self, ConfigError> {
        let value = |name| env.get(name).filter(|value| !value.is_empty());
        let required = |name| value(name).ok_or(ConfigError::Missing(name));

        let server = Server::parse(required("FILESO_SERVER")?)?;
        let allow_http = match value("ALLOW_HTTP").map(String::as_str) {
            None | Some("false") => false,
            Some("true") => true,
            Some(_) => return Err(ConfigError::Invalid("ALLOW_HTTP")),
        };
        if !server.is_https() && !allow_http {
            return Err(ConfigError::Insecure);
        }
        let key = read_key(Path::new(required("DEVICE_KEY_FILE")?))?;
        let shares = Shares::read(Path::new(required("SHARES_FILE")?))?;
        if shares.shares.iter().any(|share| !share.networks.is_empty()) {
            return Err(ConfigError::Networks);
        }
        let log_level = value("LOG_LEVEL").map_or(Ok(LogLevel::Info), |level| {
            level.parse().map_err(|_| ConfigError::Invalid("LOG_LEVEL"))
        })?;
        Ok(Self {
            server,
            key,
            shares,
            state_dir: required("STATE_DIR")?.into(),
            log_level,
        })
    }
}

fn read_key(path: &Path) -> Result<DeviceKey, ConfigError> {
    let text = std::fs::read_to_string(path).map_err(|source| ConfigError::KeyFile {
        path: path.to_owned(),
        source,
    })?;
    DeviceKey::parse(text.trim()).ok_or(ConfigError::Invalid("DEVICE_KEY_FILE"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parses with `changes` over a working setup.
    fn parse(shares: &str, changes: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let folder = tempfile::tempdir().expect("folder");
        let write = |name: &str, text: &str| {
            let path = folder.path().join(name);
            std::fs::write(&path, text).expect("written");
            path.to_string_lossy().into_owned()
        };
        let key = DeviceKey::generate().expect("random");
        let mut env = HashMap::from([
            ("FILESO_SERVER".to_owned(), "https://a.example".to_owned()),
            (
                "DEVICE_KEY_FILE".to_owned(),
                write("key", &format!("{}\n", key.reveal())),
            ),
            ("SHARES_FILE".to_owned(), write("shares.toml", shares)),
            ("STATE_DIR".to_owned(), "/var/lib/fileso-device".to_owned()),
        ]);
        for (name, value) in changes {
            env.insert((*name).to_owned(), (*value).to_owned());
        }
        Config::parse(&env)
    }

    const SHARE: &str = "[[share]]\nname = \"a\"\npath = \"/a\"\n";

    #[test]
    fn reads_a_working_setup() {
        let config = parse(SHARE, &[]).expect("valid");
        assert_eq!(config.shares.shares.len(), 1);
        assert_eq!(config.log_level, LogLevel::Info);
    }

    #[test]
    fn plain_http_needs_consent() {
        let http = ("FILESO_SERVER", "http://192.168.1.2:3000");
        assert!(matches!(parse(SHARE, &[http]), Err(ConfigError::Insecure)));
        assert!(parse(SHARE, &[http, ("ALLOW_HTTP", "true")]).is_ok());
    }

    #[test]
    fn refuses_mistakes() {
        let networks = format!("{SHARE}networks = [\"10.0.0.0/8\"]");
        assert!(matches!(parse(&networks, &[]), Err(ConfigError::Networks)));
        for change in [
            ("STATE_DIR", ""),
            ("DEVICE_KEY_FILE", "/does/not/exist"),
            ("ALLOW_HTTP", "yes"),
            ("LOG_LEVEL", "loud"),
            ("FILESO_SERVER", "a.example"),
        ] {
            assert!(parse(SHARE, &[change]).is_err(), "{change:?}");
        }
    }
}
