use serde::{Deserialize, Serialize};

pub const MAX_DELAY: f32 = 10.0;

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: String,
    pub name: String,
    pub bluetooth: bool,
    pub volume: u32,
    pub muted: bool,
    pub is_default: bool,
}

#[derive(Serialize)]
pub struct Listing {
    pub devices: Vec<Device>,
    pub active: bool,
}

/// Starting volume and mute of one device (used by the Windows engine).
#[derive(Deserialize, Clone, Copy)]
pub struct Level {
    pub volume: u32,
    pub muted: bool,
}

/// One program that is playing sound.
#[derive(Serialize, Clone, Debug)]
pub struct AppStream {
    pub id: String,
    pub name: String,
    pub detail: String,
    pub volume: u32,
    pub muted: bool,
    /// Output the stream plays on. None where the system does not let us choose.
    pub output: Option<String>,
}
