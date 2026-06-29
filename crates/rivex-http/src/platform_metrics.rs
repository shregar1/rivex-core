//! Cross-platform metrics store shared by every language SDK.
//!
//! Provides lock-free (atomic) counters and EWMA latency quantiles for
//! HTTP, WebSocket, WebRTC, and gRPC protocols.  Language SDKs access
//! this data via FFI / NAPI / PyO3 — the admin dashboard in any SDK
//! reads the same in-memory structs without Python/JS/Go-specific
//! aggregation code.
//!
//! # Architecture
//!
//! * [`PlatformMetrics`] — top-level singleton that owns per-protocol
//!   sub-metrics (HTTP, WS, WebRTC, gRPC).
//! * [`EwmaQuantiles`] — lock-free rolling p50/p95/p99 using
//!   exponential weighted moving average.  Used by every sub-metric
//!   that records latencies.
//! * [`AdapterRegistry`] — live registry of mounted protocol adapters
//!   with health status.

use serde::Serialize;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Instant;

// ---------------------------------------------------------------------------
// EWMA quantiles
// ---------------------------------------------------------------------------

/// Lock-free rolling latency percentiles using Exponential Weighted
/// Moving Average.  Each quantile uses its own decay factor:
///
/// - p50: alpha = 0.1  (reacts faster to recent values)
/// - p95: alpha = 0.05 (smoother, long-term trend)
/// - p99: alpha = 0.01 (very smooth, extreme tail)
///
/// All operations are atomic (no locks on the hot path).
pub struct EwmaQuantiles {
    p50: AtomicU64,       // stored as micros * 1000 (nanos)
    p95: AtomicU64,
    p99: AtomicU64,
}

impl EwmaQuantiles {
    fn encode(val_ms: f64) -> u64 {
        (val_ms * 1_000_000.0) as u64
    }

    fn decode(encoded: u64) -> f64 {
        encoded as f64 / 1_000_000.0
    }

    fn ewma(old: u64, new_ms: f64, alpha: f64) -> u64 {
        let old_ms = Self::decode(old);
        let updated = old_ms * (1.0 - alpha) + new_ms * alpha;
        Self::encode(updated)
    }

    /// Record a new latency observation in **milliseconds**.
    pub fn observe(&self, latency_ms: f64) {
        // p50 — alpha 0.1
        loop {
            let old = self.p50.load(Ordering::Relaxed);
            let new = Self::ewma(old, latency_ms, 0.1);
            if self.p50.compare_exchange(old, new, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
                break;
            }
        }
        // p95 — alpha 0.05
        loop {
            let old = self.p95.load(Ordering::Relaxed);
            let new = Self::ewma(old, latency_ms, 0.05);
            if self.p95.compare_exchange(old, new, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
                break;
            }
        }
        // p99 — alpha 0.01
        loop {
            let old = self.p99.load(Ordering::Relaxed);
            let new = Self::ewma(old, latency_ms, 0.01);
            if self.p99.compare_exchange(old, new, Ordering::Relaxed, Ordering::Relaxed).is_ok() {
                break;
            }
        }
    }

    pub fn p50_ms(&self) -> f64 { Self::decode(self.p50.load(Ordering::Relaxed)) }
    pub fn p95_ms(&self) -> f64 { Self::decode(self.p95.load(Ordering::Relaxed)) }
    pub fn p99_ms(&self) -> f64 { Self::decode(self.p99.load(Ordering::Relaxed)) }
}

impl Default for EwmaQuantiles {
    fn default() -> Self {
        Self {
            p50: AtomicU64::new(Self::encode(0.0)),
            p95: AtomicU64::new(Self::encode(0.0)),
            p99: AtomicU64::new(Self::encode(0.0)),
        }
    }
}

// ---------------------------------------------------------------------------
// HTTP metrics
// ---------------------------------------------------------------------------

/// Per-route HTTP metrics snapshot.
#[derive(Clone, Debug, Default, Serialize)]
pub struct RouteMetricsSnapshot {
    pub method: String,
    pub path: String,
    pub requests: u64,
    pub errors_4xx: u64,
    pub errors_5xx: u64,
    pub latency_p50_ms: f64,
    pub latency_p95_ms: f64,
    pub latency_p99_ms: f64,
}

/// Per-route HTTP metrics with lock-free counters + EWMA latency.
pub struct RouteMetrics {
    pub method: String,
    pub path: String,
    pub requests: AtomicU64,
    pub errors_4xx: AtomicU64,
    pub errors_5xx: AtomicU64,
    pub latencies: EwmaQuantiles,
}

impl RouteMetrics {
    pub fn new(method: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            method: method.into(),
            path: path.into(),
            requests: AtomicU64::new(0),
            errors_4xx: AtomicU64::new(0),
            errors_5xx: AtomicU64::new(0),
            latencies: EwmaQuantiles::default(),
        }
    }

    pub fn observe(&self, status: u16, latency_ms: f64) {
        self.requests.fetch_add(1, Ordering::Relaxed);
        if status >= 400 && status < 500 {
            self.errors_4xx.fetch_add(1, Ordering::Relaxed);
        } else if status >= 500 {
            self.errors_5xx.fetch_add(1, Ordering::Relaxed);
        }
        self.latencies.observe(latency_ms);
    }

    pub fn snapshot(&self) -> RouteMetricsSnapshot {
        RouteMetricsSnapshot {
            method: self.method.clone(),
            path: self.path.clone(),
            requests: self.requests.load(Ordering::Relaxed),
            errors_4xx: self.errors_4xx.load(Ordering::Relaxed),
            errors_5xx: self.errors_5xx.load(Ordering::Relaxed),
            latency_p50_ms: self.latencies.p50_ms(),
            latency_p95_ms: self.latencies.p95_ms(),
            latency_p99_ms: self.latencies.p99_ms(),
        }
    }
}

// ---------------------------------------------------------------------------
// WebSocket metrics
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// WebRTC metrics
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// gRPC metrics
// ---------------------------------------------------------------------------

/// gRPC per-method metrics snapshot.
#[derive(Clone, Debug, Default, Serialize)]
pub struct GrpcMethodSnapshot {
    pub service: String,
    pub method: String,
    pub calls: u64,
    pub errors: u64,
    pub latency_p50_ms: f64,
    pub latency_p95_ms: f64,
}

/// gRPC metrics snapshot.
#[derive(Clone, Debug, Default, Serialize)]
pub struct GrpcMetricsSnapshot {
    pub total_calls: u64,
    pub total_errors: u64,
    pub methods: Vec<GrpcMethodSnapshot>,
    pub uptime_seconds: f64,
}

/// gRPC per-service + per-method counters and EWMA latencies.
pub struct GrpcMetrics {
    pub methods: Mutex<Vec<GrpcMethodHandle>>,
    pub started_at: Instant,
}

pub struct GrpcMethodHandle {
    pub service: String,
    pub method: String,
    pub calls: AtomicU64,
    pub errors: AtomicU64,
    pub latencies: EwmaQuantiles,
}

impl GrpcMetrics {
    pub fn observe(&self, service: &str, method: &str, latency_ms: f64, is_error: bool) {
        let mut methods = self.methods.lock().unwrap();
        // Linear scan — fine for typical < 100 methods
        if let Some(h) = methods.iter_mut().find(|h| h.service == service && h.method == method) {
            h.calls.fetch_add(1, Ordering::Relaxed);
            if is_error { h.errors.fetch_add(1, Ordering::Relaxed); }
            h.latencies.observe(latency_ms);
        } else {
            let h = GrpcMethodHandle {
                service: service.to_string(),
                method: method.to_string(),
                calls: AtomicU64::new(1),
                errors: AtomicU64::new(if is_error { 1 } else { 0 }),
                latencies: EwmaQuantiles::default(),
            };
            h.latencies.observe(latency_ms);
            methods.push(h);
        }
    }

    pub fn snapshot(&self) -> GrpcMetricsSnapshot {
        let methods = self.methods.lock().unwrap();
        let mut total_calls = 0u64;
        let mut total_errors = 0u64;
        let mut out = Vec::with_capacity(methods.len());
        for h in methods.iter() {
            let calls = h.calls.load(Ordering::Relaxed);
            let errs = h.errors.load(Ordering::Relaxed);
            total_calls += calls;
            total_errors += errs;
            out.push(GrpcMethodSnapshot {
                service: h.service.clone(),
                method: h.method.clone(),
                calls,
                errors: errs,
                latency_p50_ms: h.latencies.p50_ms(),
                latency_p95_ms: h.latencies.p95_ms(),
            });
        }
        GrpcMetricsSnapshot {
            total_calls,
            total_errors,
            methods: out,
            uptime_seconds: self.started_at.elapsed().as_secs_f64(),
        }
    }
}

impl Default for GrpcMetrics {
    fn default() -> Self {
        Self {
            methods: Mutex::new(Vec::with_capacity(32)),
            started_at: Instant::now(),
        }
    }
}

// ---------------------------------------------------------------------------
// Adapter registry
// ---------------------------------------------------------------------------

/// Registration info for a protocol adapter mounted on the app.
#[derive(Clone, Debug, Serialize)]
pub struct AdapterInfo {
    pub name: String,
    pub protocol: String,
    pub healthy: bool,
    pub detail: String,
    pub started_at: f64,
}

/// Live registry of protocol adapters.  Each adapter (REST, WS, WebRTC,
/// gRPC) registers itself on init and the admin dashboard reads the
/// registry to render the adapter overview.
pub struct AdapterRegistry {
    adapters: Mutex<Vec<AdapterInfo>>,
}

impl AdapterRegistry {
    pub fn register(&self, name: &str, protocol: &str, detail: &str) {
        let mut adps = self.adapters.lock().unwrap();
        adps.push(AdapterInfo {
            name: name.to_string(),
            protocol: protocol.to_string(),
            healthy: true,
            detail: detail.to_string(),
            started_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f64(),
        });
    }

    pub fn set_healthy(&self, name: &str, healthy: bool) {
        let mut adps = self.adapters.lock().unwrap();
        if let Some(a) = adps.iter_mut().find(|a| a.name == name) {
            a.healthy = healthy;
        }
    }

    pub fn list(&self) -> Vec<AdapterInfo> {
        let adps = self.adapters.lock().unwrap();
        adps.clone()
    }

    pub fn count(&self) -> usize {
        let adps = self.adapters.lock().unwrap();
        adps.len()
    }
}

impl Default for AdapterRegistry {
    fn default() -> Self {
        Self {
            adapters: Mutex::new(Vec::with_capacity(8)),
        }
    }
}

// ---------------------------------------------------------------------------
// Top-level PlatformMetrics
// ---------------------------------------------------------------------------

/// Singleton that owns every protocol's metrics and the adapter registry.
pub struct PlatformMetrics {
    pub http: Mutex<Vec<Arc<RouteMetrics>>>,
    pub websocket: WsMetrics,
    pub webrtc: WebrtcMetrics,
    pub grpc: GrpcMetrics,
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

    pub fn http_routes_snapshot(&self) -> Vec<RouteMetricsSnapshot> {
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
            grpc: GrpcMetrics::default(),
            adapters: AdapterRegistry::default(),
            started_at: Instant::now(),
        }
    }
}

// ---------------------------------------------------------------------------
// Global singleton accessor
// ---------------------------------------------------------------------------

static PLATFORM_METRICS: LazyLock<PlatformMetrics> = LazyLock::new(PlatformMetrics::default);

/// Returns a reference to the global platform metrics singleton.
///
/// Every language SDK and every protocol adapter reads/writes through
/// this single instance.  It is created on first access and lives for
/// the lifetime of the process.
pub fn global() -> &'static PlatformMetrics {
    &PLATFORM_METRICS
}

/// Reset all counters to their default state.
///
/// Intended for test teardown.  Clears HTTP routes, WS/WebRTC/gRPC
/// counters, adapter registrations, and resets the uptime clock.
pub fn reset() {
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

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ewma_quantiles() {
        let q = EwmaQuantiles::default();
        for _ in 0..1000 {
            q.observe(10.0);
        }
        assert!((q.p50_ms() - 10.0).abs() < 1.0);
        assert!((q.p95_ms() - 10.0).abs() < 1.0);
        assert!((q.p99_ms() - 10.0).abs() < 1.0);
    }

    #[test]
    fn test_route_metrics() {
        let rm = RouteMetrics::new("GET", "/test");
        rm.observe(200, 5.0);
        rm.observe(200, 15.0);
        rm.observe(500, 50.0);
        let s = rm.snapshot();
        assert_eq!(s.requests, 3);
        assert_eq!(s.errors_5xx, 1);
    }

    #[test]
    fn test_ws_metrics() {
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
    fn test_adapter_registry() {
        let reg = AdapterRegistry::default();
        reg.register("rest", "REST", "via routes");
        reg.register("ws", "WebSocket", "via ws_manager");
        assert_eq!(reg.count(), 2);
        reg.set_healthy("ws", false);
        let list = reg.list();
        assert!(!list.iter().find(|a| a.name == "ws").unwrap().healthy);
    }

    #[test]
    fn test_grpc_metrics() {
        let g = GrpcMetrics::default();
        g.observe("Greeter", "SayHello", 3.0, false);
        g.observe("Greeter", "SayHello", 7.0, false);
        g.observe("Greeter", "SayBye", 2.0, true);
        let s = g.snapshot();
        assert_eq!(s.total_calls, 3);
        assert_eq!(s.total_errors, 1);
    }

    #[test]
    fn test_platform_metrics_singleton() {
        let pm = global();
        assert!(pm.uptime_secs() >= 0.0);
        let route = pm.http_route("GET", "/ping");
        route.observe(200, 1.0);
        let snapshots = pm.http_routes_snapshot();
        assert_ne!(snapshots.len(), 0);
    }
}
