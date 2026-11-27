pub mod abstraction;
pub mod data_structure;
pub mod embedded;
pub mod feeds;
pub mod metrics;
pub mod platform;
pub mod parse;
pub mod request;
pub mod response;
pub mod staticfile;

pub use abstraction::HTTPTrait;
pub use data_structure::cookie::Cookie;
pub use data_structure::{
    Body, Cache, DateHeader, DateHeaderBuilder, Form, FormField, Header, IncomingMultipart,
    IncomingMultipartBuilder, MultipartParseError, Negotiate, NegotiateBuilder,
    OutgoingMultipart, OutgoingMultipartBuilder, OutgoingPart, PathParam, QueryParam, Url,
};
pub use rivex_utility::{Negotiate as NegotiateUtil, Negotiate as NegotiateParse};
pub use staticfile::{mime_from_path, read_file, resolve_static_path};

/// Backwards-compatible alias. The runtime type lives in
/// `data_structure::multipart::incoming::MultipartForm`; the
/// historical name `HttpMultipartForm` is preserved for callers
/// that still reference it.
pub use data_structure::multipart::incoming::MultipartForm as HttpMultipartForm;

// Re-exports from `rivex-utility` (the cors/ and crypto/ modules
// that used to live here have moved there).
pub use rivex_utility::cors::{CorsConfig, CorsUtil};
pub use rivex_utility::encoding::Encoding;
pub use rivex_utility::jsonable::Jsonable;
pub use rivex_utility::webhook::WebhookVerifier;

// HTTP exception types live in the `rivex-exception` crate
// (consume via `use rivex_exception::*;`).
pub use embedded::{render_docs_html, render_health_html, render_redoc_html};
pub use rivex_utility::coerce::CoercedValue;
pub use rivex_utility::metric::PlatformMetrics as PlatformMetricsType;
pub use rivex_utility::metric::{global, reset};
pub use rivex_utility::metric::{
    AdapterInfo, AdapterRegistry, EwmaQuantiles, GRPCMethodSnapshot, GRPCMetrics,
    GRPCMetricsSnapshot, PlatformMetrics as PlatformMetricsAlias, RouteMetrics,
    RouteMetricsSnapshot, WebrtcMetrics, WebrtcMetricsSnapshot, WebrtcPeerSnapshot,
    WsMetrics, WsMetricsSnapshot,
};
pub use request::Request;
pub use response::Response;

pub use bytes::Bytes;
pub use http::header::{self, HeaderMap, HeaderName, HeaderValue};
pub use http::{Method, StatusCode, Uri, Uri as URI};

use std::future::Future;
use std::pin::Pin;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;
