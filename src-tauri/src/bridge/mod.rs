use serde::{Deserialize, Serialize};

#[allow(clippy::module_inception)]
pub mod bridge;
pub mod bridge_manager;
pub mod connection;
pub mod packets;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Device {
    pub name: String,
    pub device_type: String,
}
