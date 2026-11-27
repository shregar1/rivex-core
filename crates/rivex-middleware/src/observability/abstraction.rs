//! Observability trait interfaces and abstractions.

use crate::abstraction::MiddlewareTrait;

/// Trait for observability middleware components
/// (metrics, tracing, json logging, health check).
pub trait ObservabilityMiddlewareTrait: MiddlewareTrait {
    /// Identifies the observability surface
    /// (`metrics`, `tracing`, `json_logging`, `health_check`).
    fn observability_kind(&self) -> &'static str;
}
