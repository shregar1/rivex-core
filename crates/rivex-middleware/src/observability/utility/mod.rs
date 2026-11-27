//! Observability utilities: request-id minting, metrics state and
//! tracing-subscriber setup. Each utility implements
//! [`UtilityTrait`] as a common identity marker.

pub mod abstraction;
pub mod metrics;
pub mod request_id;
pub mod tracing;

pub use abstraction::UtilityTrait;
pub use metrics::MetricsUtil;
pub(crate) use metrics::METRICS;
pub use request_id::RequestIdUtil;
pub use tracing::TracingUtil;
