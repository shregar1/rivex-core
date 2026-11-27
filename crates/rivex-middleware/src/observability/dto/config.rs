//! Observability configuration DTO.

use super::abstraction::DtoTrait;

/// Runtime configuration for the Tier 2 observability middleware
/// suite.
///
/// All four middlewares are independent: enabling just one is fine.
/// Disabling all four (the default) is a no-op, which is what
/// preserves pre-Tier-2 performance characteristics.
#[derive(Clone, Debug, Default)]
pub struct ObservabilityConfig {
    /// Path that serves the Prometheus exposition body. The
    /// default is `/metrics`, matching the convention used by
    /// every major framework.
    pub metrics_path: Option<String>,
    /// When `true`, every request is wrapped in a `tracing` span.
    /// Span name defaults to `http_request` (see `tracing_span_name`).
    pub tracing: bool,
    /// When `true`, the JSON access-log middleware emits one
    /// structured JSON line per request via the active
    /// `tracing` subscriber.
    pub json_logging: bool,
    /// Liveness path served by the health-check middleware.
    pub liveness_path: Option<String>,
    /// Readiness path served by the health-check middleware.
    pub readiness_path: Option<String>,
}

impl DtoTrait for ObservabilityConfig {
    fn dto_kind(&self) -> &'static str {
        "config"
    }
}
