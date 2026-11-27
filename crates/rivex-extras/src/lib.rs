//! # rivex-extras
//!
//! Framework extensions bundled into a single crate so consumers can
//! `use rivex_extras::{...}` instead of wiring up several small crates.
//!
//! ## Modules
//!
//! - [`routing`] — radix-tree route matcher, path params, type constraints,
//!   regex fallback matcher, constant router. Originally `rivex-routing`.
//! - [`openapi`] — OpenAPI 3.1 spec generation. Originally `rivex-openapi`.
//! - [`asyncapi`] — AsyncAPI 2.6 spec generation for WebSocket/SSE routes.
//!   Originally `rivex-asyncapi`.
//! - [`plugins`] — optional pluggable transports (HTTP/3 via QUIC, io_uring,
//!   fiber-per-connection runtime). Originally `rivex-plugins`.

#![cfg_attr(
    not(any(feature = "http3", feature = "io-uring", feature = "fiber-engine")),
    allow(unused_imports)
)]

pub mod asyncapi;
pub mod openapi;
pub mod plugins;
pub mod routing;