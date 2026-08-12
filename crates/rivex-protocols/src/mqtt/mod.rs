//! MQTT over WebSocket IoT bridge protocol handler.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct MqttMessage {
    pub topic: String,
    pub payload: Vec<u8>,
    pub qos: u8,
}

pub struct MqttWsBridge {
    subscribers: Arc<Mutex<HashMap<String, Vec<tokio::sync::mpsc::UnboundedSender<MqttMessage>>>>>,
}

impl MqttWsBridge {
    pub fn new() -> Self {
        Self {
            subscribers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn subscribe(&self, topic: &str) -> tokio::sync::mpsc::UnboundedReceiver<MqttMessage> {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let mut subs = self.subscribers.lock().unwrap();
        subs.entry(topic.to_string()).or_default().push(tx);
        rx
    }

    pub fn publish(&self, topic: &str, payload: Vec<u8>, qos: u8) {
        let msg = MqttMessage {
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

impl Default for MqttWsBridge {
    fn default() -> Self {
        Self::new()
    }
}
