//! Metric abstraction.

/// Trait for any metric utility (EWMA quantiles, HTTP route,
/// WebSocket counters, WebRTC peer aggregates, gRPC per-method,
/// adapter registry, platform-wide aggregator).
pub trait MetricUtilityTrait: Send + Sync {
    /// Identifies the metric surface
    /// (`"ewma"`, `"http_route"`, `"websocket"`, `"webrtc"`,
    /// `"grpc"`, `"adapter_registry"`, `"platform"`).
    fn metric_kind(&self) -> &'static str;
}
