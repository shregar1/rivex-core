//! `App` and `Router` builders for state-aware, ergonomic route setup.

use rivex_server::Server;
use crate::handler::{Handler, IntoHandlerFn};
use std::sync::Arc;

/// Fluent application router supporting state injection and ergonomic route registration.
pub struct App<S = ()> {
    server: Server,
    state: Arc<S>,
}

impl App<()> {
    /// Create a new `App` instance without shared state.
    pub fn new() -> Self {
        Self {
            server: Server::new(),
            state: Arc::new(()),
        }
    }
}

impl<S: Send + Sync + 'static> App<S> {
    /// Create an `App` with shared application state.
    pub fn with_state(state: S) -> Self {
        Self {
            server: Server::new(),
            state: Arc::new(state),
        }
    }

    /// Register a route with an HTTP method, path, and ergonomic handler function.
    pub fn route<H, Args>(mut self, method: &str, path: &str, handler: H) -> Self
    where
        H: Handler<Args>,
    {
        let erased = handler.into_handler_fn(self.state.clone() as Arc<dyn std::any::Any + Send + Sync>);
        self.server.add_route(method, path, erased).expect("valid route");
        self
    }

    /// Shortcut for GET route.
    pub fn get<H, Args>(self, path: &str, handler: H) -> Self
    where
        H: Handler<Args>,
    {
        self.route("GET", path, handler)
    }

    /// Shortcut for POST route.
    pub fn post<H, Args>(self, path: &str, handler: H) -> Self
    where
        H: Handler<Args>,
    {
        self.route("POST", path, handler)
    }

    /// Shortcut for PUT route.
    pub fn put<H, Args>(self, path: &str, handler: H) -> Self
    where
        H: Handler<Args>,
    {
        self.route("PUT", path, handler)
    }

    /// Shortcut for DELETE route.
    pub fn delete<H, Args>(self, path: &str, handler: H) -> Self
    where
        H: Handler<Args>,
    {
        self.route("DELETE", path, handler)
    }

    /// Shortcut for PATCH route.
    pub fn patch<H, Args>(self, path: &str, handler: H) -> Self
    where
        H: Handler<Args>,
    {
        self.route("PATCH", path, handler)
    }

    /// Attach OpenAPI spec generation and auto-serve `/openapi.json`.
    pub fn openapi(mut self, title: &str, version: &str) -> Self {
        let mut builder = rivex_extras::openapi::OpenAPIBuilder::new(title, version);
        builder = builder.path_operation(
            "/openapi.json",
            "GET",
            rivex_extras::openapi::builder::simple_operation("OpenAPI Specification"),
        );
        let spec = builder.build();
        if let Ok(json_str) = serde_json::to_string(&spec) {
            let mut resp = rivex_http::Response::new(rivex_http::StatusCode::OK);
            resp.body = bytes::Bytes::from(json_str);
            resp.headers.insert(
                http::header::CONTENT_TYPE,
                http::HeaderValue::from_static("application/json"),
            );
            let _ = self.server.add_const_route("GET", "/openapi.json", resp);
        }
        self
    }

    /// Consume `App` and return the configured `Server`.
    pub fn into_server(self) -> Server {
        self.server
    }

    /// Run the underlying HTTP server.
    pub async fn run(self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.server.run().await
    }
}

impl Default for App<()> {
    fn default() -> Self {
        Self::new()
    }
}
