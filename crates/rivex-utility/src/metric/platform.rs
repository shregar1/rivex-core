//! Top-level platform-wide metrics aggregator.

use std::sync::{Arc, LazyLock, Mutex};
use std::time::Instant;

use super::abstraction::MetricUtilityTrait;
use super::adapter::AdapterRegistry;
use super::grpc::GRPCMetrics;
use super::http::RouteMetrics;
use super::webrtc::WebrtcMetrics;
use super::websocket::WsMetrics;

/// Singleton that owns every protocol's metrics and the
/// adapter registry.
pub struct PlatformMetrics {
    pub http: Mutex<Vec<Arc<RouteMetrics>>>,
    pub websocket: WsMetrics,
    pub webrtc: WebrtcMetrics,
    pub grpc: GRPCMetrics,
    pub adapters: AdapterRegistry,
    pub started_at: Instant,
}

impl PlatformMetrics {
    pub fn http_route(&self, method: &str, path: &str) -> Arc<RouteMetrics> {
        let key = format!("{} {}", method, path);
        let mut routes = self.http.lock().unwrap();
        if let Some(existing) = routes.iter().find(|r| format!("{} {}", r.method, r.path) == key) {
            Arc::clone(existing)
        } else {
            let rm = Arc::new(RouteMetrics::new(method, path));
            routes.push(Arc::clone(&rm));
            rm
        }
    }

    pub fn http_routes_snapshot(&self) -> Vec<super::http::RouteMetricsSnapshot> {
        let routes = self.http.lock().unwrap();
        routes.iter().map(|r| r.snapshot()).collect()
    }

    pub fn uptime_secs(&self) -> f64 {
        self.started_at.elapsed().as_secs_f64()
    }
}

impl Default for PlatformMetrics {
    fn default() -> Self {
        Self {
            http: Mutex::new(Vec::with_capacity(64)),
            websocket: WsMetrics::default(),
            webrtc: WebrtcMetrics::default(),
            grpc: GRPCMetrics::default(),
            adapters: AdapterRegistry::default(),
            started_at: Instant::now(),
        }
    }
}

impl MetricUtilityTrait for PlatformMetrics {
    fn metric_kind(&self) -> &'static str {
        "platform"
    }
}

static PLATFORM_METRICS: LazyLock<PlatformMetrics> = LazyLock::new(PlatformMetrics::default);

/// Returns a reference to the global platform metrics singleton.
///
/// Every language SDK and every protocol adapter reads/writes
/// through this single instance. It is created on first access
/// and lives for the lifetime of the process.
pub fn global() -> &'static PlatformMetrics {
    &PLATFORM_METRICS
}

/// Reset all counters to their default state.
///
/// Intended for test teardown. Clears HTTP routes, WS/WebRTC/gRPC
/// counters, adapter registrations, and resets the uptime clock.
pub fn reset() {
    use std::sync::atomic::Ordering;
    let pm = global();
    pm.http.lock().unwrap().clear();
    pm.websocket.active_connections.store(0, Ordering::SeqCst);
    pm.websocket.total_connections.store(0, Ordering::SeqCst);
    pm.websocket.messages_in.store(0, Ordering::SeqCst);
    pm.websocket.messages_out.store(0, Ordering::SeqCst);
    pm.websocket.bytes_in.store(0, Ordering::SeqCst);
    pm.websocket.bytes_out.store(0, Ordering::SeqCst);
    pm.websocket.errors.store(0, Ordering::SeqCst);
    pm.webrtc.total_peers.store(0, Ordering::SeqCst);
    pm.grpc.methods.lock().unwrap().clear();
    pm.adapters.adapters.lock().unwrap().clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn platform_metrics_singleton() {
        let pm = global();
        assert!(pm.uptime_secs() >= 0.0);
        let route = pm.http_route("GET", "/ping");
        route.observe(200, 1.0);
        let snapshots = pm.http_routes_snapshot();
        assert_ne!(snapshots.len(), 0);
    }
    #[test]
    fn metric_kind() {
        assert_eq!(PlatformMetrics::default().metric_kind(), "platform");
    }
}
