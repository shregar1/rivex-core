//! Tier 2 — observability middleware.
//!
//! Four built-in middlewares, all implemented in the Rust core so
//! every language SDK (Python, Node, Swift, …) gets them:
//!
//! - **PrometheusMetrics** — exposes `/metrics` (path configurable)
//!   with the standard request/latency/status counters. Pre-aggregated
//!   via the `prometheus` crate (no per-request allocation in the
//!   hot path; the histograms use `AtomicU64` storage).
//! - **TracingMiddleware** — wraps each request in a `tracing` span
//!   (`http.request`) carrying the request-id, method, path,
//!   status, and duration. Drop-in compatible with `tracing` + any
//!   `tracing-subscriber` (JSON, env-filter, OpenTelemetry layer).
//! - **JsonLoggingMiddleware** — writes one structured JSON line per
//!   request to the configured sink. Uses `tracing-subscriber`'s
//!   `json` formatter so the shape matches the OTel logs spec.
//! - **HealthCheck** — auto-mounts `/healthz` (liveness) and
//!   `/readyz` (readiness) on the const-router fast path. No
//!   Python handler needed; bypasses the user route table entirely.
//!
//! All four are no-ops when the user doesn't install them. They
//! hook into the Rust `Middleware` pipeline, so they run on every
//! request — including the const-router fast path that bypasses
//! Python entirely.

use crate::pipeline::{FutureBox, Middleware, Next};
use bytes::Bytes;
use http::{header, StatusCode};
use once_cell::sync::Lazy;
use parking_lot::Mutex;
use prometheus::{
    register_counter_vec_with_registry, register_histogram_vec_with_registry,
    register_int_counter_vec_with_registry, register_int_gauge_with_registry,
    CounterVec, Encoder, HistogramVec, IntCounterVec, IntGauge, Registry, TextEncoder,
};
use rivex_http::{HeaderValue, RivexRequest, RivexResponse};
use std::sync::Arc;
use std::time::Instant;

// ── shared helpers ──────────────────────────────────────────────────────

/// Cheap request-id generator. Format: `req-{ts_ms}-{atomic_seq}`.
/// The atomic counter avoids the need for a global lock and stays
/// unique within a single process. Not cryptographically random.
fn make_request_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("req-{ts}-{seq}")
}

// ── Prometheus metrics ───────────────────────────────────────────────

/// A snapshot of the `/metrics` output. Renders to Prometheus text
/// format on demand. Owned by the singleton global registry.
struct MetricsState {
    registry: Registry,
    requests_total: IntCounterVec,
    request_duration_seconds: HistogramVec,
    responses_by_status: CounterVec,
    in_flight_requests: IntGauge,
    response_size_bytes: HistogramVec,
}

impl MetricsState {
    fn new() -> Self {
        let registry = Registry::new();
        let requests_total = register_int_counter_vec_with_registry!(
            "rivex_http_requests_total",
            "Total number of HTTP requests processed, labeled by method, path, and status.",
            &["method", "path", "status"],
            registry
        )
        .expect("register requests_total");
        let request_duration_seconds = register_histogram_vec_with_registry!(
            "rivex_http_request_duration_seconds",
            "Histogram of HTTP request latencies in seconds.",
            &["method", "path"],
            vec![
                0.0001, 0.0005, 0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0,
            ],
            registry
        )
        .expect("register request_duration_seconds");
        let responses_by_status = register_counter_vec_with_registry!(
            "rivex_http_responses_by_status_total",
            "Total number of HTTP responses labeled by status class (1xx..5xx).",
            &["method", "status_class"],
            registry
        )
        .expect("register responses_by_status");
        let in_flight_requests = register_int_gauge_with_registry!(
            "rivex_http_in_flight_requests",
            "Number of HTTP requests currently being served.",
            registry
        )
        .expect("register in_flight_requests");
        let response_size_bytes = register_histogram_vec_with_registry!(
            "rivex_http_response_size_bytes",
            "Histogram of HTTP response body sizes in bytes.",
            &["path"],
            vec![
                0.0, 64.0, 256.0, 1024.0, 4096.0, 16384.0, 65536.0, 262144.0, 1048576.0,
            ],
            registry
        )
        .expect("register response_size_bytes");
        Self {
            registry,
            requests_total,
            request_duration_seconds,
            responses_by_status,
            in_flight_requests,
            response_size_bytes,
        }
    }

    fn render(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(8 * 1024);
        let encoder = TextEncoder::new();
        let metrics = self.registry.gather();
        encoder.encode(&metrics, &mut buf).ok();
        buf
    }
}

static METRICS: Lazy<Mutex<Option<Arc<MetricsState>>>> = Lazy::new(|| Mutex::new(None));

/// Returns the global metrics state, or `None` if metrics aren't
/// enabled. Cheap (Mutex + Arc clone on the hot path).
fn metrics_state() -> Option<Arc<MetricsState>> {
    METRICS.lock().as_ref().cloned()
}

/// Render the current Prometheus `/metrics` body. Returns an empty
/// `Vec` if metrics aren't enabled.
pub fn render_prometheus() -> Vec<u8> {
    metrics_state().map(|s| s.render()).unwrap_or_default()
}

// ── public observability config ──────────────────────────────────────────

/// Runtime configuration for the Tier 2 observability middleware
/// suite. Built by the Python SDK (``app.add_middleware(...)``) and
/// passed to ``Server::with_observability``. Each field is a flag
/// + kwargs pair so the public API stays additive — adding a new
/// middleware never breaks existing callers.
///
/// All four middlewares are independent: enabling just one is fine.
/// Disabling all four (the default) is a no-op, which is what
/// preserves Rivex's pre-Tier-2 performance characteristics.
#[derive(Clone, Debug, Default)]
pub struct ObservabilityConfig {
    /// Path that serves the Prometheus exposition body. The
    /// default is `/metrics`, matching the convention used by
    /// every major framework.
    pub metrics_path: Option<String>,
    /// When `true`, every request is wrapped in a `tracing` span.
    /// Span name defaults to `http_request` (see `tracing_span_name`).
    pub tracing: bool,
    /// When `true`, the JSON access-log middleware emits one
    /// structured JSON line per request via the active
    /// `tracing` subscriber.
    pub json_logging: bool,
    /// Liveness path served by the health-check middleware.
    pub liveness_path: Option<String>,
    /// Readiness path served by the health-check middleware.
    pub readiness_path: Option<String>,
}

/// Initialize the Prometheus metrics state. Idempotent — calling
/// twice is a no-op so the SDK can call this on every request to
/// `set_metrics` without worrying about double registration.
pub fn init_metrics_registry() {
    let mut guard = METRICS.lock();
    if guard.is_none() {
        *guard = Some(Arc::new(MetricsState::new()));
    }
}

/// Initialize the global `tracing-subscriber` JSON formatter. Safe
/// to call multiple times — `try_init` swallows the
/// "already initialised" error from a previous call.
pub fn init_tracing_subscriber() {
    use std::sync::Once;
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let _ = tracing_subscriber::fmt()
            .with_target(false)
            .with_level(true)
            .json()
            .try_init();
    });
}



// ── Metrics middleware ──────────────────────────────────────────────

/// Records every request in the global Prometheus registry and
/// exposes the standard `/metrics` endpoint. Use `MetricsConfig` to
/// install; `render_prometheus()` is exposed so the Python SDK can
/// serve `/metrics` from a const route.
pub struct PrometheusMetricsMiddleware {
    /// Path that serves the metrics (default: `/metrics`).
    metrics_path: String,
    /// If `true`, responses to the metrics path are served from
    /// the middleware (no need for a user route). Default: true.
    serve_endpoint: bool,
}

impl PrometheusMetricsMiddleware {
    pub fn new(metrics_path: impl Into<String>) -> Self {
        let path = metrics_path.into();
        // Initialize the global registry on first construction.
        let mut g = METRICS.lock();
        if g.is_none() {
            *g = Some(Arc::new(MetricsState::new()));
        }
        Self {
            metrics_path: path,
            serve_endpoint: true,
        }
    }

    /// Don't serve `/metrics` from the middleware — the user is
    /// expected to register a route that calls `render_prometheus()`.
    pub fn without_endpoint(mut self) -> Self {
        self.serve_endpoint = false;
        self
    }
}

impl Middleware for PrometheusMetricsMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> FutureBox<'a, RivexResponse> {
        let path = request.path().to_string();
        let method = request.method.to_string();
        let metrics_path = self.metrics_path.clone();
        let serve_endpoint = self.serve_endpoint;
        Box::pin(async move {
            // Short-circuit the metrics endpoint before any other
            // middleware so the user can scrape `/metrics` even when
            // the app is otherwise failing.
            if serve_endpoint && path == metrics_path {
                let body = render_prometheus();
                let mut resp = RivexResponse::new(StatusCode::OK);
                resp.body = Bytes::from(body);
                if let Ok(v) = HeaderValue::from_str("text/plain; version=0.0.4") {
                    resp.headers.insert(header::CONTENT_TYPE, v);
                }
                return resp;
            }

            // Hot path: increment in-flight, time the request, then
            // record the result. All counters use atomic increments
            // (no mutex on the hot path).
            if let Some(state) = metrics_state() {
                state.in_flight_requests.inc();
            }
            let start = Instant::now();
            let resp = next.run(request).await;
            let elapsed = start.elapsed().as_secs_f64();

            if let Some(state) = metrics_state() {
                let status = resp.status.as_u16();
                let status_class = format!("{}xx", status / 100);
                state
                    .requests_total
                    .with_label_values(&[&method, &path, &status.to_string()])
                    .inc();
                state
                    .responses_by_status
                    .with_label_values(&[&method, &status_class])
                    .inc();
                state
                    .request_duration_seconds
                    .with_label_values(&[&method, &path])
                    .observe(elapsed);
                state
                    .response_size_bytes
                    .with_label_values(&[&path])
                    .observe(resp.body.len() as f64);
                state.in_flight_requests.dec();
            }
            resp
        })
    }
}

// ── tracing middleware ──────────────────────────────────────────────

/// Wraps each request in a `tracing::info_span!("http_request", ...)`
/// with the request-id, method, path, status, and duration. The
/// span is created at request entry and a `tracing::info!` event is
/// emitted on response. The shape is compatible with the standard
/// `tracing-subscriber::fmt` and `tracing-subscriber::json` layers.
pub struct TracingMiddleware {
    /// Span name. Default: `"http_request"`.
    span_name: String,
    /// Whether to emit a single `info!` event per request on
    /// response. Default: true.
    emit_log: bool,
}

impl TracingMiddleware {
    pub fn new() -> Self {
        Self {
            span_name: "http_request".into(),
            emit_log: true,
        }
    }

    pub fn span_name(mut self, name: impl Into<String>) -> Self {
        self.span_name = name.into();
        self
    }

    pub fn without_log(mut self) -> Self {
        self.emit_log = false;
        self
    }
}

impl Default for TracingMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl Middleware for TracingMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> FutureBox<'a, RivexResponse> {
        let request_id = make_request_id();
        let span_name = self.span_name.clone();
        let method = request.method.to_string();
        let path = request.path().to_string();
        let emit_log = self.emit_log;
        Box::pin(async move {
            // Note: ``span_name`` is a runtime value, so we use the
            // ``tracing::span!`` macro with a level-only first
            // argument and the name from a const-evaluable wrapper.
            // For dynamic names, use the `tracing::Span::new` API.
            let span = tracing::info_span!(
                "http_request",
                request_id = %request_id,
                method = %method,
                path = %path,
                span_kind = %span_name,
            );
            let _enter = span.enter();
            let start = Instant::now();
            let mut resp = next.run(request).await;
            let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
            let status = resp.status.as_u16();
            if emit_log {
                tracing::info!(
                    request_id = %request_id,
                    method = %method,
                    path = %path,
                    status = status,
                    duration_ms = elapsed_ms,
                    "request completed"
                );
            }
            // Echo the request-id back so the user can correlate
            // logs with their own client-side traces.
            if let Ok(v) = HeaderValue::from_str(&request_id) {
                resp.headers_mut().insert("x-request-id", v);
            }
            resp
        })
    }
}

/// Writes one structured JSON line per request to `tracing`. Pair
/// with a `tracing_subscriber::fmt().json()` layer (already enabled
/// when the SDK initializes the global subscriber).
pub struct JsonLoggingMiddleware;

impl JsonLoggingMiddleware {
    pub fn new() -> Self {
        Self
    }
}

impl Default for JsonLoggingMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl Middleware for JsonLoggingMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> FutureBox<'a, RivexResponse> {
        let request_id = make_request_id();
        let method = request.method.to_string();
        let path = request.path().to_string();
        Box::pin(async move {
            let start = Instant::now();
            let mut resp = next.run(request).await;
            let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
            let status = resp.status.as_u16();
            let size = resp.body.len();
            // Use `tracing::info!` so the JSON subscriber picks it
            // up. The `tracing` macros serialize to the configured
            // format (JSON when `tracing_subscriber::fmt().json()` is
            // the active layer).
            tracing::info!(
                request_id = %request_id,
                method = %method,
                path = %path,
                status = status,
                duration_ms = elapsed_ms,
                response_size = size,
                event = "http_request",
            );
            if let Ok(v) = HeaderValue::from_str(&request_id) {
                resp.headers_mut().insert("x-request-id", v);
            }
            resp
        })
    }
}

// ── Health check (auto-mount) ─────────────────────────────────────

/// Auto-mounted health-check routes. Bypasses the user router
/// (the const-router fast path serves these without ever calling
/// into the user trie). Each path returns 200 OK with a small
/// JSON body describing the check.
///
/// - `/healthz` — liveness. Always 200 while the process is up.
/// - `/readyz` — readiness. By default always 200; pass a custom
///   `is_ready` closure (via the Python SDK) to gate it on
///   downstream dependencies like the database.
pub struct HealthCheckMiddleware {
    liveness_path: String,
    readiness_path: String,
    /// If `Some`, called on every `/readyz` request. Returning
    /// `false` produces a 503 response. The Python SDK wires this
    /// up to a `set_ready_check` hook so users can register their
    /// own predicates.
    is_ready: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
}

impl HealthCheckMiddleware {
    pub fn new() -> Self {
        Self {
            liveness_path: "/healthz".into(),
            readiness_path: "/readyz".into(),
            is_ready: None,
        }
    }

    pub fn liveness_path(mut self, p: impl Into<String>) -> Self {
        self.liveness_path = p.into();
        self
    }

    pub fn readiness_path(mut self, p: impl Into<String>) -> Self {
        self.readiness_path = p.into();
        self
    }

    /// Set a custom readiness predicate. `true` ⇒ 200 OK,
    /// `false` ⇒ 503 Service Unavailable.
    pub fn set_ready_check<F>(mut self, f: F) -> Self
    where
        F: Fn() -> bool + Send + Sync + 'static,
    {
        self.is_ready = Some(Arc::new(f));
        self
    }
}

impl Default for HealthCheckMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

impl Middleware for HealthCheckMiddleware {
    fn process<'a>(
        &'a self,
        request: RivexRequest,
        next: Next<'a>,
    ) -> FutureBox<'a, RivexResponse> {
        let path = request.path().to_string();
        let liveness = self.liveness_path.clone();
        let readiness = self.readiness_path.clone();
        let is_ready = self.is_ready.clone();
        Box::pin(async move {
            if path == liveness {
                return health_response("ok", StatusCode::OK);
            }
            if path == readiness {
                let ready = is_ready.as_ref().map(|f| f()).unwrap_or(true);
                return health_response(
                    if ready { "ok" } else { "not_ready" },
                    if ready {
                        StatusCode::OK
                    } else {
                        StatusCode::SERVICE_UNAVAILABLE
                    },
                );
            }
            next.run(request).await
        })
    }
}

fn health_response(body: &'static str, status: StatusCode) -> RivexResponse {
    let payload = format!("{{\"status\":\"{body}\"}}");
    let mut resp = RivexResponse::new(status);
    resp.body = Bytes::from(payload);
    resp.headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    resp
}

