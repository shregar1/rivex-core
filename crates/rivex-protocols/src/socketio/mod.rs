//! Socket.IO and Engine.IO protocol packet framing handler.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocketIoPacket {
    pub packet_type: u8,
    pub nsp: String,
    pub event: String,
    pub data: serde_json::Value,
}

pub struct SocketIoServer {
    rooms: Arc<Mutex<HashMap<String, Vec<String>>>>,
}

impl SocketIoServer {
    pub fn new() -> Self {
        Self {
            rooms: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn join_room(&self, sid: &str, room: &str) {
        let mut rooms = self.rooms.lock().unwrap();
        rooms.entry(room.to_string()).or_default().push(sid.to_string());
    }

    pub fn encode_packet(&self, event: &str, data: serde_json::Value) -> String {
        let pkt = serde_json::json!([event, data]);
        format!("42{}", pkt)
    }

    pub fn decode_packet(&self, raw: &str) -> Result<(String, serde_json::Value), String> {
        if raw.starts_with("42") {
            let json_str = &raw[2..];
            let val: serde_json::Value = serde_json::from_str(json_str).map_err(|e| e.to_string())?;
            if let Some(arr) = val.as_array() {
                if !arr.is_empty() {
                    let event = arr[0].as_str().unwrap_or_default().to_string();
                    let data = if arr.len() > 1 { arr[1].clone() } else { serde_json::Value::Null };
                    return Ok((event, data));
                }
            }
        }
        Err("Invalid Socket.IO packet".to_string())
    }
}

impl Default for SocketIoServer {
    fn default() -> Self {
        Self::new()
    }
}
