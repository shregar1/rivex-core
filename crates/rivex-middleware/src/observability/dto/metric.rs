//! Metrics state DTO.

use prometheus::{
    register_counter_vec_with_registry, register_histogram_vec_with_registry,
    register_int_counter_vec_with_registry, register_int_gauge_with_registry,
    CounterVec, Encoder, HistogramVec, IntCounterVec, IntGauge, Registry, TextEncoder,
};

use super::abstraction::DtoTrait;


pub(crate) struct MetricsState {
    pub(crate) registry: Registry,
    pub(crate) requests_total: IntCounterVec,
    pub(crate) request_duration_seconds: HistogramVec,
    pub(crate) responses_by_status: CounterVec,
    pub(crate) in_flight_requests: IntGauge,
    pub(crate) response_size_bytes: HistogramVec,
}

impl MetricsState {
    pub(crate) fn new() -> Self {
        let registry = Registry::new();
        let requests_total = register_int_counter_vec_with_registry!(
            "http_requests_total",
            "Total number of HTTP requests processed, labeled by method, path, and status.",
            &["method", "path", "status"],
            registry
        )
        .expect("register requests_total");
        let request_duration_seconds = register_histogram_vec_with_registry!(
            "http_request_duration_seconds",
            "Histogram of HTTP request latencies in seconds.",
            &["method", "path"],
            vec![
                0.0001, 0.0005, 0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0,
            ],
            registry
        )
        .expect("register request_duration_seconds");
        let responses_by_status = register_counter_vec_with_registry!(
            "http_responses_by_status_total",
            "Total number of HTTP responses labeled by status class (1xx..5xx).",
            &["method", "status_class"],
            registry
        )
        .expect("register responses_by_status");
        let in_flight_requests = register_int_gauge_with_registry!(
            "http_in_flight_requests",
            "Number of HTTP requests currently being served.",
            registry
        )
        .expect("register in_flight_requests");
        let response_size_bytes = register_histogram_vec_with_registry!(
            "http_response_size_bytes",
            "Histogram of HTTP response body sizes in bytes.",
            &["path"],
            vec![
                0.0, 64.0, 256.0, 1024.0, 4096.0, 16384.0, 65536.0, 262144.0, 1048576.0,
            ],
            registry
        )
        .expect("register response_size_bytes");
        Self {
            registry,
            requests_total,
            request_duration_seconds,
            responses_by_status,
            in_flight_requests,
            response_size_bytes,
        }
    }

    pub(crate) fn render(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(8 * 1024);
        let encoder = TextEncoder::new();
        let metrics = self.registry.gather();
        encoder.encode(&metrics, &mut buf).ok();
        buf
    }
}

impl DtoTrait for MetricsState {
    fn dto_kind(&self) -> &'static str {
        "metrics"
    }
}
