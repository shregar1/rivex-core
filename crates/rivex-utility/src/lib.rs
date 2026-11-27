//! Cross-cutting utility abstractions for the Rivex workspace.
//!
//! Each utility component (hashing, id minting, masking, signing,
//! …) implements [`UtilityTrait`] as a common identity marker and
//! exposes its operations as inherent methods on a concrete
//! type.

pub mod abstraction;
pub mod auth_header;
pub mod base64;
pub mod client_ip;
pub mod coerce;
pub mod cookie;
pub mod cors;
pub mod crypto;
pub mod datetime;
pub mod encoding;
pub mod etag;
pub mod file;
pub mod headers;
pub mod host;
pub mod jsonable;
pub mod jwt;
pub mod metric;
pub mod negotiate;
pub mod protocol;
pub mod query_string;
pub mod redirect;
pub mod session;
pub mod sse_event;
pub mod staticfile;
pub mod urn;
pub mod validation;
pub mod webhook;

pub use abstraction::UtilityTrait;
pub use auth_header::AuthHeader;
pub use base64::Base64Util;
pub use client_ip::ClientIpExtractor;
pub use coerce::{Coerce, CoercedValue};
pub use cookie::CookieUtil;
pub use datetime::DateTimeUtil;
pub use file::content_type::ContentType;
pub use headers::HeadersUtil;
pub use metric::{global, reset, PlatformMetrics};
pub use negotiate::Negotiate;
pub use query_string::QueryString;
pub use sse_event::SSEEvent as SseEvent;
pub use staticfile::StaticFile;
pub use urn::Uuid;
