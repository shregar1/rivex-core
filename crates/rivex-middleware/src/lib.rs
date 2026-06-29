pub mod auth;
pub mod compress;
pub mod cors;
pub mod https_redirect;
pub mod logging;
pub mod observability;
pub mod pipeline;
pub mod rate_limit;
pub mod security;

pub use pipeline::{Middleware, Next, Pipeline};

pub use auth::{JwtAuthConfig, JwtAuthMiddleware, JwtClaims};
pub use compress::CompressionMiddleware;
pub use cors::CorsMiddleware;
pub use https_redirect::HttpsRedirectMiddleware;
pub use logging::LoggingMiddleware;
pub use observability::{
    init_metrics_registry, init_tracing_subscriber, render_prometheus,
    HealthCheckMiddleware, JsonLoggingMiddleware, ObservabilityConfig,
    PrometheusMetricsMiddleware, TracingMiddleware,
};
pub use rate_limit::RateLimiter;
pub use security::{
    BodyLimitMiddleware, CorsMiddleware as CorsSecurityMiddleware, CsrfMiddleware,
    HstsMiddleware, TrustedHostsMiddleware, XssEscapingMiddleware,
};
