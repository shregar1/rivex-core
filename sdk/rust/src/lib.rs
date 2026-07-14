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
//! use rivex_sdk::server::Server;
//!
//! #[tokio::main]
//! async fn main() {
//!     let server = Server::new();
//!     server.add_route("GET", "/", |_req| {
//!         rivex_sdk::http::RivexResponse::json(
//!             rivex_sdk::http::StatusCode::OK,
//!             &serde_json::json!({"hello": "world"}),
//!         )
//!     });
//!     server.serve_sync("0.0.0.0:8080").unwrap();
//! }
//! ```

pub mod prelude {
    pub use rivex_http::*;
    pub use rivex_routing::*;
    pub use rivex_middleware::*;
    pub use rivex_server::*;
    pub use rivex_ws::*;
    pub use rivex_openapi::*;
    pub use rivex_asyncapi::*;
}

pub use rivex_http as http;
pub use rivex_routing as routing;
pub use rivex_middleware as middleware;
pub use rivex_server as server;
pub use rivex_ws as ws;
pub use rivex_openapi as openapi;
pub use rivex_asyncapi as asyncapi;
