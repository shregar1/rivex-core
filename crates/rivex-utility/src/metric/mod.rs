//! Metric utilities.
//!
//! One file per metric type:
//! - [`abstraction`] — [`MetricUtilityTrait`]
//! - [`ewma`] — lock-free EWMA p50/p95/p99
//! - [`http`] — per-route HTTP counters + latency
//! - [`websocket`] — connection & message counters
//! - [`webrtc`] — peer / room / packet aggregates
//! - [`grpc`] — per-method + per-service counters
//! - [`adapter`] — adapter registry
//! - [`platform`] — top-level singleton + `global()` + `reset()`
//!
//! All concrete metric types implement [`MetricUtilityTrait`].

pub mod abstraction;
pub mod adapter;
pub mod ewma;
pub mod grpc;
pub mod http;
pub mod platform;
pub mod webrtc;
pub mod websocket;

pub use abstraction::MetricUtilityTrait;
pub use adapter::{AdapterInfo, AdapterRegistry};
pub use ewma::EwmaQuantiles;
pub use grpc::{GRPCMethodHandle, GRPCMethodSnapshot, GRPCMetrics, GRPCMetricsSnapshot};
pub use http::{RouteMetrics, RouteMetricsSnapshot};
pub use platform::{global, reset, PlatformMetrics};
pub use webrtc::{WebrtcMetrics, WebrtcMetricsSnapshot, WebrtcPeerSnapshot};
pub use websocket::{WsMetrics, WsMetricsSnapshot};
