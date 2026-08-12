//! WebTransport QUIC stream and datagram session handler.

use bytes::Bytes;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct WebTransportDatagram {
    pub session_id: String,
    pub payload: Bytes,
}

pub struct WebTransportServer {
    sessions: Arc<Mutex<HashMap<String, tokio::sync::mpsc::UnboundedSender<WebTransportDatagram>>>>,
}

impl WebTransportServer {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn register_session(&self, session_id: &str) -> tokio::sync::mpsc::UnboundedReceiver<WebTransportDatagram> {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let mut map = self.sessions.lock().unwrap();
        map.insert(session_id.to_string(), tx);
        rx
    }

    pub fn send_datagram(&self, session_id: &str, payload: Bytes) -> Result<(), String> {
        let map = self.sessions.lock().unwrap();
        if let Some(tx) = map.get(session_id) {
            tx.send(WebTransportDatagram {
                session_id: session_id.to_string(),
                payload,
            })
            .map_err(|e| e.to_string())
        } else {
            Err("Session not found".to_string())
        }
    }
}

impl Default for WebTransportServer {
    fn default() -> Self {
        Self::new()
    }
}
