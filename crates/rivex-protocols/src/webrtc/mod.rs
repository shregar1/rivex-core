//! WebRTC SDP and ICE signaling session manager.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalMessage {
    pub session_id: String,
    pub signal_type: String, // "offer", "answer", "candidate"
    pub sdp_or_candidate: String,
}

pub struct WebRTCSignaling {
    sessions: Arc<Mutex<HashMap<String, Vec<tokio::sync::mpsc::UnboundedSender<SignalMessage>>>>>,
}

impl WebRTCSignaling {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn join_session(&self, session_id: &str) -> tokio::sync::mpsc::UnboundedReceiver<SignalMessage> {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let mut map = self.sessions.lock().unwrap();
        map.entry(session_id.to_string()).or_default().push(tx);
        rx
    }

    pub fn broadcast_signal(&self, msg: SignalMessage) {
        let mut map = self.sessions.lock().unwrap();
        if let Some(senders) = map.get_mut(&msg.session_id) {
            senders.retain(|tx| tx.send(msg.clone()).is_ok());
        }
    }
}

impl Default for WebRTCSignaling {
    fn default() -> Self {
        Self::new()
    }
}
