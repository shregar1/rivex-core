//! Tier 2 — observability middleware.
//!
//! Four built-in middlewares, all implemented in the Rust core so
//! every language SDK gets them: Prometheus metrics, tracing span
//! logging, JSON access logging, and auto-mounted health checks.
//!
//! All four are independent; disabling all (the default) is a no-op
//! that preserves  pre-Tier-2 performance characteristics.

pub mod abstraction;
pub mod dto;
pub mod health_check;
pub mod json_logging;
pub mod metrics;
pub mod tracing;
pub mod utility;

pub use abstraction::ObservabilityMiddlewareTrait;
pub use dto::{DtoTrait, ObservabilityConfig};
pub use health_check::HealthCheckMiddleware;
pub use json_logging::JsonLoggingMiddleware;
pub use metrics::PrometheusMetricsMiddleware;
pub use tracing::TracingMiddleware;
pub use utility::{MetricsUtil, RequestIdUtil, TracingUtil, UtilityTrait};
