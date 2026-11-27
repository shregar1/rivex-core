//! MQTT over WebSocket IoT bridge protocol handler.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct MQTTMessage {
    pub topic: String,
    pub payload: Vec<u8>,
    pub qos: u8,
}

pub struct MQTTWsBridge {
    subscribers: Arc<Mutex<HashMap<String, Vec<tokio::sync::mpsc::UnboundedSender<MQTTMessage>>>>>,
}

impl MQTTWsBridge {
    pub fn new() -> Self {
        Self {
            subscribers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn subscribe(&self, topic: &str) -> tokio::sync::mpsc::UnboundedReceiver<MQTTMessage> {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let mut subs = self.subscribers.lock().unwrap();
        subs.entry(topic.to_string()).or_default().push(tx);
        rx
    }

    pub fn publish(&self, topic: &str, payload: Vec<u8>, qos: u8) {
        let msg = MQTTMessage {
            topic: topic.to_string(),
            payload,
            qos,
        };
        let mut subs = self.subscribers.lock().unwrap();
        if let Some(list) = subs.get_mut(topic) {
            list.retain(|tx| tx.send(msg.clone()).is_ok());
        }
    }
}

impl Default for MQTTWsBridge {
    fn default() -> Self {
        Self::new()
    }
}
