//! gRPC per-method metrics.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use serde::Serialize;

use super::abstraction::MetricUtilityTrait;
use super::ewma::EwmaQuantiles;

/// gRPC per-method metrics snapshot.
#[derive(Clone, Debug, Default, Serialize)]
pub struct GRPCMethodSnapshot {
    pub service: String,
    pub method: String,
    pub calls: u64,
    pub errors: u64,
    pub latency_p50_ms: f64,
    pub latency_p95_ms: f64,
}

/// gRPC metrics snapshot.
#[derive(Clone, Debug, Default, Serialize)]
pub struct GRPCMetricsSnapshot {
    pub total_calls: u64,
    pub total_errors: u64,
    pub methods: Vec<GRPCMethodSnapshot>,
    pub uptime_seconds: f64,
}

/// One gRPC method's per-counter handle.
pub struct GRPCMethodHandle {
    pub service: String,
    pub method: String,
    pub calls: AtomicU64,
    pub errors: AtomicU64,
    pub latencies: EwmaQuantiles,
}

/// gRPC per-service + per-method counters and EWMA latencies.
pub struct GRPCMetrics {
    pub methods: Mutex<Vec<GRPCMethodHandle>>,
    pub started_at: Instant,
}

impl GRPCMetrics {
    pub fn observe(&self, service: &str, method: &str, latency_ms: f64, is_error: bool) {
        let mut methods = self.methods.lock().unwrap();
        if let Some(h) = methods.iter_mut().find(|h| h.service == service && h.method == method) {
            h.calls.fetch_add(1, Ordering::Relaxed);
            if is_error { h.errors.fetch_add(1, Ordering::Relaxed); }
            h.latencies.observe(latency_ms);
        } else {
            let h = GRPCMethodHandle {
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

    pub fn snapshot(&self) -> GRPCMetricsSnapshot {
        let methods = self.methods.lock().unwrap();
        let mut total_calls = 0u64;
        let mut total_errors = 0u64;
        let mut out = Vec::with_capacity(methods.len());
        for h in methods.iter() {
            let calls = h.calls.load(Ordering::Relaxed);
            let errs = h.errors.load(Ordering::Relaxed);
            total_calls += calls;
            total_errors += errs;
            out.push(GRPCMethodSnapshot {
                service: h.service.clone(),
                method: h.method.clone(),
                calls,
                errors: errs,
                latency_p50_ms: h.latencies.p50_ms(),
                latency_p95_ms: h.latencies.p95_ms(),
            });
        }
        GRPCMetricsSnapshot {
            total_calls,
            total_errors,
            methods: out,
            uptime_seconds: self.started_at.elapsed().as_secs_f64(),
        }
    }
}

impl Default for GRPCMetrics {
    fn default() -> Self {
        Self {
            methods: Mutex::new(Vec::with_capacity(32)),
            started_at: Instant::now(),
        }
    }
}

impl MetricUtilityTrait for GRPCMetrics {
    fn metric_kind(&self) -> &'static str {
        "grpc"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grpc_metrics() {
        let g = GRPCMetrics::default();
        g.observe("Greeter", "SayHello", 3.0, false);
        g.observe("Greeter", "SayHello", 7.0, false);
        g.observe("Greeter", "SayBye", 2.0, true);
        let s = g.snapshot();
        assert_eq!(s.total_calls, 3);
        assert_eq!(s.total_errors, 1);
    }
    #[test]
    fn metric_kind() {
        assert_eq!(GRPCMetrics::default().metric_kind(), "grpc");
    }
}
