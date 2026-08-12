pub mod compress;
pub mod cookie;
pub mod cors;
pub mod crypto;
pub mod date_header;
pub mod embedded;
pub mod exceptions;
pub mod feeds;
pub mod headers;
pub mod metrics;
pub mod multipart;
pub mod negotiate;
pub mod parse;
pub mod platform;
pub mod platform_metrics;
pub mod request;
pub mod response;
pub mod staticfile;

pub use cookie::{parse_cookies, SetCookie};
pub use cors::CorsConfig;
pub use exceptions::{
    BadRequestException, BaseException, ConcurrencyConflictException,
    ConnectionFailureException, ConflictException, ConstraintViolationException,
    DatabaseTimeoutException, DuplicateKeyException, ForbiddenException,
    InternalServerException, NotFoundException, RivexException, TimeoutException,
    UnauthenticatedException, UnauthorizedException, UnprocessableEntityException,
    ValidationErrorItem,
};
pub use date_header::DateHeader;
pub use embedded::{render_docs_html, render_health_html, render_redoc_html};
pub use parse::CoercedValue;
pub use platform_metrics::{
    global as platform_metrics, AdapterInfo, AdapterRegistry, EwmaQuantiles, GrpcMetrics,
    GrpcMetricsSnapshot, PlatformMetrics, RouteMetrics, RouteMetricsSnapshot, WebrtcMetrics,
    WebrtcMetricsSnapshot, WsMetrics, WsMetricsSnapshot,
};
pub use request::RivexRequest;
pub use response::RivexResponse;
pub use staticfile::{mime_from_path, read_file, resolve_static_path};
pub use crypto::{
    jsonable_encoder,
    webhook_verify, webhook_verify_generic, webhook_verify_github, webhook_verify_stripe,
};

pub use bytes::Bytes;
pub use http::header::{self, HeaderMap, HeaderName, HeaderValue};
pub use http::{Method, StatusCode, Uri};

use std::future::Future;
use std::pin::Pin;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
