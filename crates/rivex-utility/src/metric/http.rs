//! Per-route HTTP metrics.

use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;

use super::abstraction::MetricUtilityTrait;
use super::ewma::EwmaQuantiles;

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

impl MetricUtilityTrait for RouteMetrics {
    fn metric_kind(&self) -> &'static str {
        "http_route"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_metrics() {
        let rm = RouteMetrics::new("GET", "/test");
        rm.observe(200, 5.0);
        rm.observe(200, 15.0);
        rm.observe(500, 50.0);
        let s = rm.snapshot();
        assert_eq!(s.requests, 3);
        assert_eq!(s.errors_5xx, 1);
    }
    #[test]
    fn metric_kind() {
        assert_eq!(RouteMetrics::new("GET", "/x").metric_kind(), "http_route");
    }
}
