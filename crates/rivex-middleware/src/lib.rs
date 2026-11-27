pub mod abstraction;
pub mod audit;
pub mod auth;
pub mod authorization;
pub mod compress;
pub mod data_protection;
pub mod etag;
pub mod flags;
pub mod idempotency;
pub mod logging;
pub mod observability;
pub mod pipeline;
pub mod rate_limit;
pub mod real_ip;
pub mod request;
pub mod security;
pub mod trusted_proxy;

pub use abstraction::MiddlewareTrait;
pub use pipeline::{Middleware, Next, Pipeline};

pub use rivex_constant::{
    APIStatus, CacheTTL, ContentType, RequestHeader, RequestMethod, RequestPagination,
    ResponseStatusCode,
};

pub use audit::{AuditLoggerConfig, AuditLoggerMiddleware, AuditOutcome};
pub use auth::{
    APIKey, APIKeyAuthConfig, APIKeyAuthMiddleware, AuthIdentity, AuthMiddlewareTrait,
    AuthVerifier, BasicAuthConfig, BasicAuthIdentity, BasicAuthMiddleware, Credential,
    JWTAuthConfig, JWTAuthMiddleware, JWTClaims,
};
pub use authorization::{AuthorizationConfig, AuthorizationMiddleware, AuthorizationPolicy};
pub use compress::{CompressionMiddleware, CompressionMiddlewareTrait};
pub use flags::{Crc32, FlagContext, FlagDefinition, FlagRegistry, FlagTrait};
pub use idempotency::{IdempotencyConfig, IdempotencyMiddleware, IdempotencyMiddlewareTrait};
pub use logging::{LoggingMiddleware, LoggingMiddlewareTrait};
pub use observability::{
    HealthCheckMiddleware, JsonLoggingMiddleware, MetricsUtil, ObservabilityConfig,
    ObservabilityMiddlewareTrait, PrometheusMetricsMiddleware, RequestIdUtil, TracingMiddleware,
    TracingUtil,
};
pub use rate_limit::{IpRateLimiter, RateLimiter, RateLimiterTrait, RequestRateLimiter};
pub use real_ip::{ClientIp, RealIpMiddleware, RealIpMiddlewareTrait};
pub use etag::{EtagMiddleware, EtagMiddlewareTrait};
pub use trusted_proxy::TrustedProxyMatcher;
pub use request::{
    CorrelationId, CorrelationIdMiddleware, EndedAt, EndedAtMiddleware, ReferenceHeaderMiddleware,
    ReferenceUrn, RequestId, RequestIdHeaderMiddleware, RequestIdMiddleware, StartedAt,
    StartedAtMiddleware, SubjectId, TenantId, RequestTimeoutMiddleware, RequestValidationConfig,
    RequestValidationMiddleware,
};
pub use security::{
    BodyLimitMiddleware, CORSMiddleware, CSRFMiddleware, HSTSMiddleware, HTTPSRedirectMiddleware,
    SecurityHeadersBuilder, SecurityHeadersConfig, SecurityHeadersMiddleware,
    SecurityMiddlewareTrait, TrustedHostsMiddleware, XSSEscapingMiddleware,
};
