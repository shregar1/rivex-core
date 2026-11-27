//! Observability DTOs: metric snapshots and configuration records.

pub mod abstraction;
pub mod config;
pub mod metric;

pub use abstraction::DtoTrait;
pub use config::ObservabilityConfig;
pub(crate) use metric::MetricsState;
