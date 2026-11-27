//! WebSocket metrics.

use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};

use serde::Serialize;

use super::abstraction::MetricUtilityTrait;

/// WebSocket metrics snapshot.
#[derive(Clone, Debug, Default, Serialize)]
pub struct WsMetricsSnapshot {
    pub active_connections: i64,
    pub total_connections: u64,
    pub messages_in: u64,
    pub messages_out: u64,
    pub bytes_in: u64,
    pub bytes_out: u64,
    pub errors: u64,
}

/// Lock-free WebSocket connection & message counters.
pub struct WsMetrics {
    pub active_connections: AtomicI64,
    pub total_connections: AtomicU64,
    pub messages_in: AtomicU64,
    pub messages_out: AtomicU64,
    pub bytes_in: AtomicU64,
    pub bytes_out: AtomicU64,
    pub errors: AtomicU64,
}

impl WsMetrics {
    pub fn connect(&self) {
        self.active_connections.fetch_add(1, Ordering::Relaxed);
        self.total_connections.fetch_add(1, Ordering::Relaxed);
    }

    pub fn disconnect(&self) {
        self.active_connections.fetch_sub(1, Ordering::Relaxed);
    }

    pub fn message_in(&self, size: u64) {
        self.messages_in.fetch_add(1, Ordering::Relaxed);
        self.bytes_in.fetch_add(size, Ordering::Relaxed);
    }

    pub fn message_out(&self, size: u64) {
        self.messages_out.fetch_add(1, Ordering::Relaxed);
        self.bytes_out.fetch_add(size, Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> WsMetricsSnapshot {
        WsMetricsSnapshot {
            active_connections: self.active_connections.load(Ordering::Relaxed),
            total_connections: self.total_connections.load(Ordering::Relaxed),
            messages_in: self.messages_in.load(Ordering::Relaxed),
            messages_out: self.messages_out.load(Ordering::Relaxed),
            bytes_in: self.bytes_in.load(Ordering::Relaxed),
            bytes_out: self.bytes_out.load(Ordering::Relaxed),
            errors: self.errors.load(Ordering::Relaxed),
        }
    }
}

impl Default for WsMetrics {
    fn default() -> Self {
        Self {
            active_connections: AtomicI64::new(0),
            total_connections: AtomicU64::new(0),
            messages_in: AtomicU64::new(0),
            messages_out: AtomicU64::new(0),
            bytes_in: AtomicU64::new(0),
            bytes_out: AtomicU64::new(0),
            errors: AtomicU64::new(0),
        }
    }
}

impl MetricUtilityTrait for WsMetrics {
    fn metric_kind(&self) -> &'static str {
        "websocket"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ws_metrics() {
        let ws = WsMetrics::default();
        ws.connect();
        ws.connect();
        ws.disconnect();
        ws.message_in(100);
        ws.message_out(200);
        let s = ws.snapshot();
        assert_eq!(s.active_connections, 1);
        assert_eq!(s.total_connections, 2);
        assert_eq!(s.messages_in, 1);
        assert_eq!(s.bytes_out, 200);
    }
    #[test]
    fn metric_kind() {
        assert_eq!(WsMetrics::default().metric_kind(), "websocket");
    }
}
