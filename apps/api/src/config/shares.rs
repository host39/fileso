//! The shares file (`SHARES_FILE`, TOML). See `docs/shares.md`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use fileso_core::{Access, Share, ShareName};
use serde::Deserialize;

/// Shares with their folders on this machine.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Shares {
    pub shares: Vec<Share>,
    pub folders: BTreeMap<ShareName, PathBuf>,
}

#[derive(Debug, thiserror::Error)]
pub enum SharesError {
    #[error("api.config.shares.unreadable {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("api.config.shares.invalid {0}")]
    Parse(#[from] toml::de::Error),
    #[error("api.config.shares.invalid share '{name}': {reason}")]
    Share { name: String, reason: String },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SharesFile {
    #[serde(default, rename = "share")]
    shares: Vec<ShareEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShareEntry {
    name: String,
    path: PathBuf,
    #[serde(default)]
    access: AccessEntry,
    #[serde(default)]
    networks: Vec<String>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum AccessEntry {
    #[default]
    ReadOnly,
    ReadWrite,
}

impl Shares {
    pub fn read(path: &Path) -> Result<Self, SharesError> {
        let text = std::fs::read_to_string(path).map_err(|source| SharesError::Read {
            path: path.to_owned(),
            source,
        })?;
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Self, SharesError> {
        let file: SharesFile = toml::from_str(text)?;
        let mut result = Self::default();
        for entry in file.shares {
            let invalid = |reason: String| SharesError::Share {
                name: entry.name.clone(),
                reason,
            };
            let name = ShareName::parse(&entry.name).map_err(|error| invalid(error.to_string()))?;
            if !entry.path.is_absolute() {
                return Err(invalid("path must be absolute".to_owned()));
            }
            let networks = entry
                .networks
                .iter()
                .map(|network| {
                    network
                        .parse()
                        .map_err(|_| invalid(format!("'{network}' is not a network in CIDR form")))
                })
                .collect::<Result<_, _>>()?;
            if result.folders.insert(name.clone(), entry.path).is_some() {
                return Err(SharesError::Share {
                    name: entry.name,
                    reason: "the name is used twice".to_owned(),
                });
            }
            result.shares.push(Share {
                name,
                access: match entry.access {
                    AccessEntry::ReadOnly => Access::ReadOnly,
                    AccessEntry::ReadWrite => Access::ReadWrite,
                },
                networks,
            });
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_are_read_only_and_need_an_account_unless_stated() {
        let parsed = Shares::parse(
            r#"
            [[share]]
            name = "media"
            path = "/srv/media"

            [[share]]
            name = "inbox"
            path = "/srv/inbox"
            access = "read_write"
            networks = ["192.168.1.0/24"]
            "#,
        )
        .expect("valid");
        assert_eq!(parsed.shares[0].access, Access::ReadOnly);
        assert!(parsed.shares[0].networks.is_empty());
        assert_eq!(parsed.shares[1].access, Access::ReadWrite);
        assert_eq!(parsed.shares[1].networks.len(), 1);
        assert_eq!(
            parsed.folders[&parsed.shares[1].name],
            Path::new("/srv/inbox")
        );
    }

    #[test]
    fn an_empty_file_shares_nothing() {
        assert_eq!(Shares::parse("").expect("valid"), Shares::default());
    }

    #[test]
    fn refuses_mistakes_instead_of_guessing() {
        let share = |extra: &str| format!("[[share]]\nname = \"a\"\npath = \"/a\"\n{extra}");
        for text in [
            share("acces = \"read_write\""),
            share("access = \"write\""),
            share("networks = [\"192.168.1.1\"]"),
            format!("{}\n{}", share(""), share("")),
            "[[share]]\nname = \"a\"\npath = \"relative\"".to_owned(),
            "[[share]]\nname = \"A b\"\npath = \"/a\"".to_owned(),
            "[[shares]]\nname = \"a\"\npath = \"/a\"".to_owned(),
        ] {
            assert!(Shares::parse(&text).is_err(), "{text}");
        }
    }
}
