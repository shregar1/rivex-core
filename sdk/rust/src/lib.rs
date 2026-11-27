//! # Rivex SDK — All-in-one re-export for Rust consumers.
//!
//! This crate re-exports every Rivex core crate so external Rust
//! projects can depend on a single `rivex-sdk` crate instead of
//! individually tracking each sub-crate.

pub mod prelude {
    pub use rivex_http::*;
    pub use rivex_extras::routing::*;
    pub use rivex_extras::openapi::*;
    pub use rivex_extras::asyncapi::*;
    #[allow(unused_imports)]
    pub use rivex_extras::plugins::*;
    pub use rivex_middleware::*;
    pub use rivex_server::*;
    pub use rivex_extract::prelude::*;
    pub use rivex_ws::*;
    pub use rivex_protocols::*;
}

pub use rivex_http as http;
pub use rivex_extras::routing as routing;
pub use rivex_extras::openapi as openapi;
pub use rivex_extras::asyncapi as asyncapi;
pub use rivex_extras::plugins as plugins;
pub use rivex_middleware as middleware;
pub use rivex_server as server;
pub use rivex_extract as extract;
pub use rivex_ws as ws;
pub use rivex_protocols as protocols;
