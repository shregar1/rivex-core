//! Prometheus metrics middleware.

use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{FutureBox, Middleware, Next};
use bytes::Bytes;
use http::{header, StatusCode};
use rivex_http::{HeaderValue, Request, Response};
use std::sync::Arc;
use std::time::Instant;

use super::abstraction::ObservabilityMiddlewareTrait;
use super::utility::{MetricsUtil, METRICS};
use crate::observability::dto::MetricsState;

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
        // Initialise the global registry on first construction.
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

impl MiddlewareTrait for PrometheusMetricsMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "observability_metrics"
    }
}

impl ObservabilityMiddlewareTrait for PrometheusMetricsMiddleware {
    fn observability_kind(&self) -> &'static str {
        "metrics"
    }
}

impl Middleware for PrometheusMetricsMiddleware {
    fn process<'a>(
        &'a self,
        request: Request,
        next: Next<'a>,
    ) -> FutureBox<'a, Response> {
        let path = request.path().to_string();
        let method = request.method.to_string();
        let metrics_path = self.metrics_path.clone();
        let serve_endpoint = self.serve_endpoint;
        Box::pin(async move {
            if serve_endpoint && path == metrics_path {
                let body = MetricsUtil::render();
                let mut resp = Response::new(StatusCode::OK);
                resp.body = Bytes::from(body);
                if let Ok(v) = HeaderValue::from_str("text/plain; version=0.0.4") {
                    resp.headers.insert(header::CONTENT_TYPE, v);
                }
                return resp;
            }

            if let Some(state) = MetricsUtil::state() {
                state.in_flight_requests.inc();
            }
            let start = Instant::now();
            let resp = next.run(request).await;
            let elapsed = start.elapsed().as_secs_f64();

            if let Some(state) = MetricsUtil::state() {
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
