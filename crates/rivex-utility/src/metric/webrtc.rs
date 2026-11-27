//! WebRTC metrics.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use serde::Serialize;

use super::abstraction::MetricUtilityTrait;

/// Per-peer WebRTC metrics.
#[derive(Clone, Debug, Serialize)]
pub struct WebrtcPeerSnapshot {
    pub peer_id: String,
    pub ice_state: String,
    pub tracks: u32,
    pub data_channels: u32,
    pub rtt_ms: f64,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub packets_lost: u64,
}

/// WebRTC metrics snapshot.
#[derive(Clone, Debug, Default, Serialize)]
pub struct WebrtcMetricsSnapshot {
    pub total_peers: u64,
    pub peers: Vec<WebrtcPeerSnapshot>,
    pub rooms: Vec<String>,
    pub total_tracks: u64,
    pub total_packets_lost: u64,
}

/// WebRTC aggregate metrics (room count, conference count, etc.).
pub struct WebrtcMetrics {
    pub total_peers: AtomicU64,
    pub rooms: Mutex<Vec<String>>,
    pub conference_count: AtomicU64,
    pub total_packets_lost: AtomicU64,
}

impl WebrtcMetrics {
    pub fn snapshot(&self) -> WebrtcMetricsSnapshot {
        WebrtcMetricsSnapshot {
            total_peers: self.total_peers.load(Ordering::Relaxed),
            peers: Vec::new(), // per-peer data fed externally
            rooms: self.rooms.lock().unwrap().clone(),
            total_tracks: 0,
            total_packets_lost: self.total_packets_lost.load(Ordering::Relaxed),
        }
    }
}

impl Default for WebrtcMetrics {
    fn default() -> Self {
        Self {
            total_peers: AtomicU64::new(0),
            rooms: Mutex::new(Vec::new()),
            conference_count: AtomicU64::new(0),
            total_packets_lost: AtomicU64::new(0),
        }
    }
}

impl MetricUtilityTrait for WebrtcMetrics {
    fn metric_kind(&self) -> &'static str {
        "webrtc"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metric_kind() {
        assert_eq!(WebrtcMetrics::default().metric_kind(), "webrtc");
    }
}
