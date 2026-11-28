use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::bridge::Device;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClipboardPayload {
    // pub format: String,
    pub content: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FileRequestPayload {
    pub file_name: String,
    pub file_size: u64,
    pub mime_type: String,
    pub transfer_mode: String,
    pub transfer_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FileResponsePayload {
    pub transfer_id: String,
    pub accepted: bool,
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ErrorPayload {
    pub code: String,
    pub context: String,
    pub message: String,
}

// struct InnerData{
//     z : String
// }
//
// struct Data{
//     x : i64,
//     y : u32,
//     v : Vec<InnerData>
// }

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ConnectionDetails {
    pub bluetooth_address: Option<String>,
    pub websocket_url: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Advertisement {
    pub device: Device,
    pub connection_details: ConnectionDetails,
    pub capabilities: Vec<String>,
    pub protocol_version: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TextPayload {
    pub content: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AutomergeSyncPayload {
    pub note_id: String,
    pub message: Vec<u8>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "payload")]
pub enum Payload {
    Ping,
    Pong,
    Clipboard(ClipboardPayload),
    FileRequest(FileRequestPayload),
    FileResponse(FileResponsePayload),
    Error(ErrorPayload),
    Text(TextPayload),
    AutomergeSync(AutomergeSyncPayload),
}
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Packet {
    pub timestamp: u64,
    #[serde(flatten)]
    pub payload: Payload,
}

impl Packet {
    pub fn new(payload: Payload) -> Self {
        Self {
            payload,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("We traveled back in time")
                .as_secs(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_packet_ping_serialization() {
        let packet = Packet::new(Payload::Ping);
        let serialized = serde_json::to_string(&packet).expect("Failed to serialize");
        assert!(serialized.contains(r#""type":"Ping""#));

        let deserialized: Packet =
            serde_json::from_str(&serialized).expect("Failed to deserialize");
        match deserialized.payload {
            Payload::Ping => (),
            _ => panic!("Expected Ping payload"),
        }
    }

    #[test]
    fn test_packet_clipboard_serialization() {
        let payload = ClipboardPayload {
            content: "Hello from test!".into(),
        };
        let packet = Packet::new(Payload::Clipboard(payload));
        let serialized = serde_json::to_string(&packet).expect("Failed to serialize");
        assert!(serialized.contains("Hello from test!"));

        let deserialized: Packet =
            serde_json::from_str(&serialized).expect("Failed to deserialize");
        match deserialized.payload {
            Payload::Clipboard(clip) => assert_eq!(clip.content, "Hello from test!"),
            _ => panic!("Expected Clipboard payload"),
        }
    }

    #[test]
    fn test_packet_automerge_sync_serialization() {
        let payload = AutomergeSyncPayload {
            note_id: "note-123".into(),
            message: vec![1, 2, 3, 4],
        };
        let packet = Packet::new(Payload::AutomergeSync(payload));
        let serialized = serde_json::to_string(&packet).expect("Failed to serialize");

        let deserialized: Packet =
            serde_json::from_str(&serialized).expect("Failed to deserialize");
        match deserialized.payload {
            Payload::AutomergeSync(sync) => {
                assert_eq!(sync.note_id, "note-123");
                assert_eq!(sync.message, vec![1, 2, 3, 4]);
            }
            _ => panic!("Expected AutomergeSync payload"),
        }
    }
}
