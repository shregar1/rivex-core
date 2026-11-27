mod handler;
mod listener;
pub mod security;
pub mod sync_server;
pub mod websocket;

pub use handler::{HandlerFn, HandlerResponse};
pub use security::{
    CORSConfig, CSRFConfig, HSTSConfig, SecurityConfig, TrustedHostsConfig, XSSConfig,
};
use rivex_middleware::Pipeline;
use rivex_extras::routing::{ConstRouter, Router};
use bytes::Bytes;
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Arc;
pub use sync_server::{serve_sync, SyncHandlerFn, SyncServerState};
pub use websocket::{WsConnection, WsHandlerFn};

pub struct Server {
    router: Router<HandlerFn>,
    ws_routes: HashMap<String, WsHandlerFn>,
    pipeline: Pipeline,
    const_router: ConstRouter,
    config: ServerConfig,
    /// Tier 1 security config (CORS, CSRF, HSTS, trusted hosts,
    /// XSS escaping, body size limit). `None` means no security
    /// middleware is installed — preserves the pre-Tier-1 default
    /// for backward compatibility.
    security: Option<SecurityConfig>,
    /// Tier 2 observability config (Prometheus, tracing, JSON
    /// log, health check). Same defaulting semantics as
    /// `security`: `None` means no observability middleware
    /// is installed and the existing per-request path is
    /// unchanged.
    observability: Option<rivex_middleware::ObservabilityConfig>,
    /// Tier 4 JWT auth config (optional).
    jwt_auth: Option<rivex_middleware::JWTAuthConfig>,
    /// Tier 5 native middleware — each is independent. `None`
    /// means the middleware is not installed; the per-request
    /// path is unchanged from the pre-Tier-5 default. Stores the
    /// already-built middleware (not a config) so the ``run()``
    /// path can move it into the pipeline without cloning a
    /// ``Box<dyn Fn>`` predicate for ``AuthorizationMiddleware``.
    security_headers: Option<rivex_middleware::SecurityHeadersMiddleware>,
    request_timeout: Option<rivex_middleware::RequestTimeoutMiddleware>,
    request_validation: Option<rivex_middleware::RequestValidationMiddleware>,
    audit_logger: Option<rivex_middleware::AuditLoggerMiddleware>,
    authorization: Option<rivex_middleware::AuthorizationMiddleware>,
    idempotency: Option<rivex_middleware::IdempotencyMiddleware>,
}

pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    /// Maximum number of requests per keep-alive connection
    /// before the server closes it. `0` means unlimited.
    pub max_requests: u32,
    /// Idle timeout in seconds before the server closes an
    /// idle keep-alive connection. `0` means no timeout.
    pub idle_timeout: u64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 8000,
            max_requests: 1000,
            idle_timeout: 60,
        }
    }
}

impl Server {
    pub fn new() -> Self {
        Self {
            router: Router::new(),
            ws_routes: HashMap::new(),
            pipeline: Pipeline::new(),
            const_router: ConstRouter::new(),
            config: ServerConfig::default(),
            security: None,
            observability: None,
            jwt_auth: None,
            security_headers: None,
            request_timeout: None,
            request_validation: None,
            audit_logger: None,
            authorization: None,
            idempotency: None,
        }
    }

    pub fn with_config(config: ServerConfig) -> Self {
        Self {
            router: Router::new(),
            ws_routes: HashMap::new(),
            pipeline: Pipeline::new(),
            const_router: ConstRouter::new(),
            config,
            security: None,
            observability: None,
            jwt_auth: None,
            security_headers: None,
            request_timeout: None,
            request_validation: None,
            audit_logger: None,
            authorization: None,
            idempotency: None,
        }
    }

    /// Install Tier 1 security middleware (CORS, CSRF, HSTS,
    /// trusted-host, XSS escaping, body-size cap). Calling more
    /// than once replaces the previous config; merging is the
    /// caller's responsibility. All protections are no-ops if
    /// the corresponding field in `SecurityConfig` is `None`.
    pub fn with_security(mut self, config: SecurityConfig) -> Self {
        self.security = Some(config);
        self
    }

    /// Install Tier 2 observability middleware. The config is a
    /// bag of independent flags (one per middleware) so a server
    /// can run just Prometheus + health-check, or all four, or
    /// none (default). When `None` is the installed value, the
    /// observability pipeline is a no-op and Rivex behaves
    /// exactly as it did pre-Tier-2.
    pub fn with_observability(
        mut self,
        config: rivex_middleware::ObservabilityConfig,
    ) -> Self {
        // Eager-init the prometheus registry on the server side
        // so the `/metrics` endpoint can serve data even on the
        // first request — the dispatcher still routes through
        // the health-check / prometheus middleware at request
        // time, but the state is ready before run() starts.
        if config.metrics_path.is_some() {
            rivex_middleware::MetricsUtil::init();
        }
        if config.json_logging {
            rivex_middleware::TracingUtil::init();
        }
        self.observability = Some(config);
        self
    }

    /// Install JWT authentication middleware. Every request is
    /// checked for a valid `Authorization: Bearer <token>` header.
    /// Invalid / missing tokens receive a 401 response. Valid
    /// tokens have their decoded claims stored in request
    /// extensions (`.extension::<JWTClaims>()`).
    pub fn with_jwt_auth(mut self, config: rivex_middleware::JWTAuthConfig) -> Self {
        self.jwt_auth = Some(config);
        self
    }

    // ── Tier 5 native middleware builders ──────────────────────────
    //
    // Each builder stores its config on the Server; ``run()``
    // walks the configs in pipeline order and pushes the
    // corresponding ``Arc<dyn Middleware>`` into the pipeline.
    // Calling a builder a second time replaces the previous
    // config; merging is the caller's responsibility. ``None``
    // means the middleware is not installed (preserves the
    // pre-Tier-5 default).

    /// Install the security-headers middleware. Emits the
    /// CSP/X-Frame-Options/X-Content-Type-Options/Referrer-Policy
    /// etc. response headers configured in `config`.
    pub fn with_security_headers(
        mut self,
        middleware: rivex_middleware::SecurityHeadersMiddleware,
    ) -> Self {
        self.security_headers = Some(middleware);
        self
    }

    /// Install the request-timeout middleware. The duration is
    /// the wall-clock budget per request; overdue requests get
    /// ``503 Service Unavailable`` (or the configured status).
    pub fn with_request_timeout(
        mut self,
        middleware: rivex_middleware::RequestTimeoutMiddleware,
    ) -> Self {
        self.request_timeout = Some(middleware);
        self
    }

    /// Install the request-validation middleware (content-type
    /// allow-list on mutating methods, required headers,
    /// body-size cap).
    pub fn with_request_validation(
        mut self,
        middleware: rivex_middleware::RequestValidationMiddleware,
    ) -> Self {
        self.request_validation = Some(middleware);
        self
    }

    /// Install the audit-logger middleware. Writes one JSON line
    /// per request via ``tracing``.
    pub fn with_audit_logger(
        mut self,
        middleware: rivex_middleware::AuditLoggerMiddleware,
    ) -> Self {
        self.audit_logger = Some(middleware);
        self
    }

    /// Install the authorization middleware. Reads the
    /// ``JWTClaims`` extension installed by JWT auth and rejects
    /// requests whose claims do not satisfy the policy. Build
    /// with ``AuthorizationMiddleware::with_config(cfg)`` (the
    /// predicate variant inside ``AuthorizationConfig`` is moved
    /// into the middleware, so it cannot be cloned).
    pub fn with_authorization(
        mut self,
        middleware: rivex_middleware::AuthorizationMiddleware,
    ) -> Self {
        self.authorization = Some(middleware);
        self
    }

    /// Install the idempotency middleware. Reads the
    /// ``Idempotency-Key`` header on mutating requests, caches
    /// the first response under the supplied TTL, replays it
    /// for subsequent requests with the same key. Note the
    /// Rust instance uses an in-memory cache (one process);
    /// for distributed deployments swap the cache via the
    /// Python side ``IdempotencyMiddleware``.
    pub fn with_idempotency(
        mut self,
        middleware: rivex_middleware::IdempotencyMiddleware,
    ) -> Self {
        self.idempotency = Some(middleware);
        self
    }

    /// Read-only view of the current security config.
    pub fn security(&self) -> Option<&SecurityConfig> {
        self.security.as_ref()
    }

    pub fn add_route(
        &mut self,
        method: &str,
        path: &str,
        handler: HandlerFn,
    ) -> Result<(), rivex_extras::routing::InsertError> {
        self.router.insert(method, path, handler)
    }

    /// Register a const (pre-baked) response. Same idea as Robyn's
    /// `ConstRouter` — the response is fully built at registration
    /// time and the per-request cost is one `Bytes::clone` (refcount
    /// bump) plus a single `write_all()` syscall on the hot path.
    pub fn add_const_route(
        &mut self,
        method: &str,
        path: &str,
        response: rivex_http::Response,
    ) -> Result<(), rivex_extras::routing::ConstInsertError> {
        self.const_router.insert(method, path, response)
    }

    /// Register a WebSocket handler. The handler is invoked when a request
    /// arrives with WebSocket upgrade headers on a matching path; it
    /// receives a [`WsConnection`] wrapping the two halves of the upgraded
    /// connection (decoded inbound frames + encoded outbound frames) and
    /// runs until it returns or the peer closes.
    pub fn add_websocket_route(&mut self, path: &str, handler: WsHandlerFn) {
        self.ws_routes.insert(path.to_string(), handler);
    }

    pub fn add_middleware(&mut self, mw: impl rivex_middleware::Middleware) {
        self.pipeline.add(mw);
    }

    pub fn add_middleware_arc(&mut self, mw: Arc<dyn rivex_middleware::Middleware>) {
        self.pipeline.add_arc(mw);
    }

    pub async fn run(mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let addr = format!("{}:{}", self.config.host, self.config.port);
        let mut pipeline = self.pipeline;
        // Auto-wire Tier 1 security middlewares (TrustedHosts,
        // CORS, CSRF, BodyLimit, XSSEscaping, HSTS) into the
        // pipeline when the user installed a security config. The
        // order matters: cheapest reject checks first.
        if let Some(sec) = &self.security {
            if let Some(th) = &sec.trusted_hosts {
                pipeline.add_at(0, rivex_middleware::TrustedHostsMiddleware::new(
                    th.allowed.clone(),
                ));
            }
            // CORS preflight must run BEFORE the const_router / trie
            // dispatch so OPTIONS preflights return 200 even for paths
            // with no user-registered OPTIONS handler.
            if let Some(cors) = &sec.cors {
                pipeline.add_at(
                    if sec.trusted_hosts.is_some() { 1 } else { 0 },
                    rivex_middleware::CORSMiddleware::permissive()
                        .origins(
                            &cors.allow_origins
                                .iter()
                                .map(String::as_str)
                                .collect::<Vec<_>>(),
                        )
                        .methods(
                            &cors.allow_methods
                                .iter()
                                .map(String::as_str)
                                .collect::<Vec<_>>(),
                        )
                        .headers(
                            &cors.allow_headers
                                .iter()
                                .map(String::as_str)
                                .collect::<Vec<_>>(),
                        )
                        .expose(
                            &cors.expose_headers
                                .iter()
                                .map(String::as_str)
                                .collect::<Vec<_>>(),
                        )
                        .credentials(cors.allow_credentials)
                        .max_age(cors.max_age),
                );
            }
            if let Some(csrf) = &sec.csrf {
                pipeline.add(rivex_middleware::CSRFMiddleware::new(
                    csrf.cookie_name.clone(),
                    csrf.header_name.clone(),
                )
                .safe_methods(csrf.safe_methods.clone())
                .enforce(csrf.enforce));
            }
            if let Some(max) = sec.max_body_size {
                pipeline.add(rivex_middleware::BodyLimitMiddleware::new(max));
            }
            if let Some(xss) = &sec.xss {
                if xss.auto_escape_html {
                    pipeline.add(rivex_middleware::XSSEscapingMiddleware::new());
                }
            }
            if let Some(hsts) = &sec.hsts {
                pipeline.add(rivex_middleware::HSTSMiddleware::new(
                    hsts.max_age,
                    hsts.include_subdomains,
                    hsts.preload,
                ));
            }
        }
        // Auto-wire Tier 2 observability middlewares. Each
        // enabled flag installs the corresponding middleware on
        // the request pipeline. The health-check middleware
        // installs a const-router shortcut so /healthz and
        // /readyz don't go through the user route table.
        let mut const_router = self.const_router;
        if let Some(obs) = &self.observability {
            if obs.json_logging {
                pipeline.add(rivex_middleware::JsonLoggingMiddleware::new());
            }
            if obs.tracing {
                pipeline.add(rivex_middleware::TracingMiddleware::new());
            }
            if let Some(path) = &obs.metrics_path {
                pipeline.add(rivex_middleware::PrometheusMetricsMiddleware::new(
                    path.clone(),
                ));
            }
            if let (Some(live), Some(ready)) =
                (&obs.liveness_path, &obs.readiness_path)
            {
                // Health-check responses go on the const-router
                // so they bypass the user pipeline entirely. This
                // guarantees liveness/readiness probes succeed
                // even when user code panics or hangs.
                let live_body =
                    Bytes::from_static(b"{\"status\":\"ok\"}");
                let mut live_resp = rivex_http::Response::new(
                    rivex_http::StatusCode::OK,
                );
                live_resp.body = live_body;
                live_resp.headers.insert(
                    http::header::CONTENT_TYPE,
                    rivex_http::HeaderValue::from_static("application/json"),
                );
                let _ = const_router.insert("GET", live, live_resp);

                let ready_body =
                    Bytes::from_static(b"{\"status\":\"ok\"}");
                let mut ready_resp = rivex_http::Response::new(
                    rivex_http::StatusCode::OK,
                );
                ready_resp.body = ready_body;
                ready_resp.headers.insert(
                    http::header::CONTENT_TYPE,
                    rivex_http::HeaderValue::from_static("application/json"),
                );
                let _ = const_router.insert("GET", ready, ready_resp);
            }
        }
        // Auto-wire Tier 4 JWT auth.
        if let Some(jwt) = &self.jwt_auth {
            pipeline.add(rivex_middleware::JWTAuthMiddleware::new(
                rivex_middleware::JWTAuthConfig {
                    secret: jwt.secret.clone(),
                    algorithm: jwt.algorithm.clone(),
                    issuer: jwt.issuer.clone(),
                    audience: jwt.audience.clone(),
                    required: jwt.required,
                    ..Default::default()
                },
            ));
        }

        // Auto-wire Tier 5 native middleware. Order: cheapest
        // reject checks first, then context injection, then
        // body / type validation, then the audit tap (so it
        // sees the final status after every other middleware
        // has had a say), then authorization at the very end
        // (it depends on JWTClaims the JWT step installed).
        //
        // The middleware objects on self are owned (not clones of
        // Config) so each ``pipeline.add`` moves the value out of
        // ``self``. We do this AFTER every other config-driven
        // section so the take+move compiles cleanly without
        // fighting the borrow checker.
        if let Some(mw) = self.security_headers.take() {
            pipeline.add_arc(Arc::new(mw));
        }
        if let Some(mw) = self.request_validation.take() {
            pipeline.add_arc(Arc::new(mw));
        }
        if let Some(mw) = self.request_timeout.take() {
            pipeline.add_arc(Arc::new(mw));
        }
        if let Some(mw) = self.authorization.take() {
            pipeline.add_arc(Arc::new(mw));
        }
        // Idempotency middleware (replays cached responses).
        // Placed near the bottom so its short-circuit happens
        // after auth — an unauthenticated idempotent request is
        // still rejected.
        if let Some(mw) = self.idempotency.take() {
            pipeline.add_arc(Arc::new(mw));
        }
        // Audit logger LAST so the status / duration it records
        // reflect everything above this point.
        if let Some(mw) = self.audit_logger.take() {
            pipeline.add_arc(Arc::new(mw));
        }
        let date_header = Arc::new(rivex_http::DateHeader::spawn());

        // Pre-build hyper::Response for each const route so the per-request
        // cost in the async listener is a single HashMap probe + Response clone
        // (Arc refcount bumps), not a header iteration + HeaderName parsing +
        // StatusCode construction + DATE header formatting.
        let const_hyper_responses = build_const_hyper_responses(&const_router, &date_header);

        let state = Arc::new(ServerState {
            router: self.router,
            ws_routes: self.ws_routes,
            pipeline,
            const_router,
            date_header,
            security: self.security,
            const_hyper_responses,
        });
        listener::serve(&addr, state).await
    }
}

impl Default for Server {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) struct ServerState {
    pub router: Router<HandlerFn>,
    pub ws_routes: HashMap<String, WsHandlerFn>,
    pub pipeline: Pipeline,
    pub const_router: ConstRouter,
    pub date_header: Arc<rivex_http::DateHeader>,
    pub security: Option<SecurityConfig>,
    /// Pre-built `hyper::Response` for each const route, keyed by
    /// `(Method, path)` via a nested `HashMap`. Built once at `serve()`
    /// startup so the per-request cost is two `HashMap` probes
    /// (`Method: Copy + Hash` for the outer key, `&str` borrow for the
    /// inner path via `String: Borrow<str>`) + `Response::clone()` —
    /// no `String` allocation per request. (Prior layout keyed on
    /// `(String, String)` and allocated two Strings on the hot path.)
    pub const_hyper_responses:
        HashMap<rivex_http::Method, HashMap<String, hyper::Response<crate::handler::ResponseBody>>>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn dummy_handler() -> HandlerFn {
        Arc::new(|_req| {
            Box::pin(async {
                HandlerResponse::Full(rivex_http::Response::new(rivex_http::StatusCode::OK))
            })
        })
    }

    #[test]
    fn test_server_config_default() {
        let config = ServerConfig::default();
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 8000);
        assert_eq!(config.max_requests, 1000);
        assert_eq!(config.idle_timeout, 60);
    }

    #[test]
    fn test_server_new() {
        let server = Server::new();
        assert_eq!(server.config.host, "127.0.0.1");
        assert_eq!(server.config.port, 8000);
    }

    #[test]
    fn test_server_with_config() {
        let config = ServerConfig {
            host: "0.0.0.0".to_string(),
            port: 3000,
            max_requests: 500,
            idle_timeout: 30,
        };
        let server = Server::with_config(config);
        assert_eq!(server.config.host, "0.0.0.0");
        assert_eq!(server.config.port, 3000);
        assert_eq!(server.config.max_requests, 500);
        assert_eq!(server.config.idle_timeout, 30);
    }

    #[test]
    fn test_server_default() {
        let server = Server::default();
        assert_eq!(server.config.host, "127.0.0.1");
        assert_eq!(server.config.port, 8000);
    }

    #[test]
    fn test_add_route() {
        let mut server = Server::new();
        let result = server.add_route("GET", "/health", dummy_handler());
        assert!(result.is_ok());
    }

    #[test]
    fn test_add_route_duplicate() {
        let mut server = Server::new();
        server.add_route("GET", "/health", dummy_handler()).unwrap();
        let result = server.add_route("GET", "/health", dummy_handler());
        assert!(result.is_err());
    }
}

/// Build a `HashMap<(method, path), hyper::Response>` for every const route.
/// Called once at server startup. Each entry is a fully-built hyper::Response
/// with status, headers (including DATE, content-type, content-length), and
/// a `ResponseBody::Const` body. The per-request cost in the async listener
/// is then just a HashMap probe + `Response::clone()` (Arc refcount bumps).
fn build_const_hyper_responses(
    const_router: &ConstRouter,
    date_header: &rivex_http::DateHeader,
) -> HashMap<rivex_http::Method, HashMap<String, hyper::Response<crate::handler::ResponseBody>>>
{
    let mut out: HashMap<
        rivex_http::Method,
        HashMap<String, hyper::Response<crate::handler::ResponseBody>>,
    > = HashMap::new();
    let date_bytes = date_header.as_bytes();

    for method_str in const_router.methods() {
        let Ok(method) = rivex_http::Method::from_str(&method_str) else { continue };
        let paths = const_router.paths(&method_str);
        if paths.is_empty() { continue; }
        let mut by_path: HashMap<String, hyper::Response<crate::handler::ResponseBody>> =
            HashMap::with_capacity(paths.len());
        for path in paths {
            let Some(cached) = const_router.get(&method, &path) else { continue };
            let mut resp = hyper::Response::new(crate::handler::ResponseBody::Const(
                crate::handler::ConstBody(cached.body.clone()),
            ));
            *resp.status_mut() = hyper::StatusCode::from_u16(cached.status.as_u16())
                .unwrap_or(hyper::StatusCode::OK);
            let headers = resp.headers_mut();
            for (name, value) in cached.headers.iter() {
                if let (Ok(n), Ok(v)) = (
                    hyper::http::HeaderName::from_bytes(name.as_str().as_bytes()),
                    hyper::http::HeaderValue::from_bytes(value.as_bytes()),
                ) {
                    headers.append(n, v);
                }
            }
            if let Ok(v) = hyper::http::HeaderValue::from_bytes(&date_bytes) {
                headers.insert(hyper::http::header::DATE, v);
            }
            by_path.insert(path, resp);
        }
        out.insert(method, by_path);
    }
    out
}


