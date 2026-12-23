//! Devices the owner registered. Each connects to the server by itself and offers its own shares.

pub mod entities;
pub mod repositories;
pub mod services;

pub use crate::domains::devices::entities::{Device, DeviceKey, DeviceKind, DeviceName};
pub use crate::domains::devices::repositories::DeviceRepository;
pub use crate::domains::devices::services::DeviceService;
