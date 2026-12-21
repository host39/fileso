use std::fmt;
use std::net::IpAddr;

use ipnet::IpNet;

use crate::domains::files::entities::EntryPath;
use crate::shared::errors::{DomainError, DomainResult};

/// Who asks. An owner signed in, or a program holds one of the owner's access tokens. Anyone else
/// is known only by address.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Caller {
    Owner,
    Network(IpAddr),
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Access {
    #[default]
    ReadOnly,
    ReadWrite,
}

/// The name of a share in URLs and lists.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ShareName(String);

impl ShareName {
    pub const MAX_LENGTH: usize = 64;

    pub fn parse(text: &str) -> DomainResult<Self> {
        let valid = (1..=Self::MAX_LENGTH).contains(&text.len())
            && !text.starts_with('-')
            && text
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-');
        if valid {
            Ok(Self(text.to_owned()))
        } else {
            Err(DomainError::validation(
                "A share name has 1 to 64 lowercase letters, digits and '-', and does not start with '-'.",
            )
            .with_field("share"))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ShareName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// A folder the operator exposes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Share {
    pub name: ShareName,
    pub access: Access,
    /// Networks whose clients may use the share without signing in.
    pub networks: Vec<IpNet>,
}

impl Share {
    pub fn admits(&self, caller: Caller) -> bool {
        match caller {
            Caller::Owner => true,
            Caller::Network(address) => {
                let address = address.to_canonical();
                self.networks
                    .iter()
                    .any(|network| network.contains(&address))
            }
        }
    }
}

/// A path in a share.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Place {
    pub share: ShareName,
    pub path: EntryPath,
}

impl Place {
    pub fn new(share: ShareName, path: EntryPath) -> Self {
        Self { share, path }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_names_fit_a_url_segment() {
        for name in ["media", "a", "photos-2026"] {
            assert!(ShareName::parse(name).is_ok(), "{name}");
        }
        for name in ["", "Media", "-a", "a/b", "a.b", "a b", &"a".repeat(65)] {
            assert!(ShareName::parse(name).is_err(), "{name}");
        }
    }

    #[test]
    fn admits_owners_and_listed_networks_only() {
        let share = Share {
            name: ShareName::parse("media").expect("name"),
            access: Access::ReadOnly,
            networks: vec!["192.168.1.0/24".parse().expect("network")],
        };
        let network = |text: &str| Caller::Network(text.parse().expect("address"));
        assert!(share.admits(Caller::Owner));
        assert!(share.admits(network("192.168.1.7")));
        assert!(share.admits(network("::ffff:192.168.1.7")));
        assert!(!share.admits(network("192.168.2.7")));
        assert!(!share.admits(network("::1")));
    }
}
