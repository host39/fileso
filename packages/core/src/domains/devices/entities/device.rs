use std::fmt;
use std::time::SystemTime;

use uuid::Uuid;

use crate::shared::errors::{DomainError, DomainResult};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Device {
    pub id: Uuid,
    pub name: DeviceName,
    pub kind: DeviceKind,
    pub created_at: SystemTime,
    /// When it last connected or disconnected. `None` until it connected once.
    pub seen_at: Option<SystemTime>,
}

/// What the device is, for its picture.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeviceKind {
    Desktop,
    Laptop,
    Phone,
    Server,
}

/// What the owner calls the device.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeviceName(String);

impl DeviceName {
    const MAX_CHARS: usize = 64;

    pub fn parse(text: &str) -> DomainResult<Self> {
        let name = text.trim();
        let length = name.chars().count();
        if length == 0 || length > Self::MAX_CHARS || name.chars().any(char::is_control) {
            return Err(DomainError::validation(format!(
                "A device name has 1 to {} characters.",
                Self::MAX_CHARS
            ))
            .with_field("name"));
        }
        Ok(Self(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DeviceName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_short_and_printable() {
        let name = DeviceName::parse("  Jo's phone ").expect("valid");
        assert_eq!(name.as_str(), "Jo's phone");
        for text in ["", "  ", "a\nb", &"a".repeat(65)] {
            assert!(DeviceName::parse(text).is_err(), "{text:?}");
        }
    }
}
