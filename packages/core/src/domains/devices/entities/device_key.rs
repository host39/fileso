use std::fmt;

use sha2::{Digest, Sha256};

use crate::shared::errors::{DomainError, DomainResult};

/// Marks a key, so that people and secret scanners recognize one.
const PREFIX: &str = "fsd_";
const RANDOM_BYTES: usize = 32;

/// The secret a device connects with. It opens nothing but the connection of this device. The
/// server keeps only its digest, which is enough for a random secret of this length.
#[derive(Clone, Eq, PartialEq)]
pub struct DeviceKey(String);

impl DeviceKey {
    pub fn generate() -> DomainResult<Self> {
        let mut random = [0; RANDOM_BYTES];
        getrandom::fill(&mut random)
            .map_err(|error| DomainError::internal("core.devices.random.failed", error))?;
        let digits: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
        Ok(Self(format!("{PREFIX}{digits}")))
    }

    /// `None` when `text` cannot be a key.
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.strip_prefix(PREFIX)?;
        let is_key =
            digits.len() == 2 * RANDOM_BYTES && digits.bytes().all(|byte| byte.is_ascii_hexdigit());
        is_key.then(|| Self(text.to_owned()))
    }

    pub fn digest(&self) -> [u8; 32] {
        Sha256::digest(&self.0).into()
    }

    /// The secret itself, to hand to the device once.
    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for DeviceKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("DeviceKey(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_unique_and_survive_a_round_trip() {
        let key = DeviceKey::generate().expect("random");
        assert_eq!(DeviceKey::parse(key.reveal()), Some(key.clone()));
        assert_ne!(DeviceKey::generate().expect("random"), key);
        assert_eq!(format!("{key:?}"), "DeviceKey(..)");
        for text in ["", "fsd_", "fsd_00", &key.reveal()[4..]] {
            assert_eq!(DeviceKey::parse(text), None, "{text}");
        }
    }
}
