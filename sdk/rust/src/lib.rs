//! # Rivex SDK — All-in-one re-export for Rust consumers.
//!
//! This crate re-exports every Rivex core crate so external Rust
//! projects can depend on a single `rivex-sdk` crate instead of
//! individually tracking each sub-crate.
//!
//! ## Usage
//!
//! ```rust,no_run
//! use rivex_sdk::prelude::*;
//! use std::sync::Arc;
//!
//! #[get("/")]
//! async fn hello() -> JsonResponse<serde_json::Value> {
//!     JsonResponse(serde_json::json!({"hello": "world"}))
//! }
//! ```

pub mod prelude {
    pub use rivex_http::*;
    pub use rivex_routing::*;
    pub use rivex_middleware::*;
    pub use rivex_server::*;
    pub use rivex_extract::prelude::*;
    pub use rivex_macros::*;
    pub use rivex_ws::*;
    pub use rivex_openapi::*;
    pub use rivex_asyncapi::*;
    pub use rivex_protocols::*;
}

pub use rivex_http as http;
pub use rivex_routing as routing;
pub use rivex_middleware as middleware;
pub use rivex_server as server;
pub use rivex_extract as extract;
pub use rivex_macros as macros;
pub use rivex_ws as ws;
pub use rivex_openapi as openapi;
pub use rivex_asyncapi as asyncapi;
pub use rivex_protocols as protocols;
