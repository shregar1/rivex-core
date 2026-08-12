//! `TypedHeader<T>` — extract a typed HTTP header value.

use rivex_http::RivexRequest;
use std::sync::Arc;
use crate::{extract::FromRequest, rejection::Rejection};

/// A trait for types that can be parsed from a raw header value string.
pub trait Header: Sized + Send {
    /// The canonical header name (lowercase), e.g. `"authorization"`.
    fn name() -> &'static str;
    /// Parse the raw header value string.
    fn parse(value: &str) -> Result<Self, String>;
}

/// Extract a typed HTTP header.
///
/// # Example
/// ```rust,no_run
/// use rivex_extract::extract::header::{Header, TypedHeader};
///
/// struct Authorization(String);
///
/// impl Header for Authorization {
///     fn name() -> &'static str { "authorization" }
///     fn parse(v: &str) -> Result<Self, String> {
///         v.strip_prefix("Bearer ")
///             .map(|t| Authorization(t.to_owned()))
///             .ok_or_else(|| "expected `Bearer <token>`".into())
///     }
/// }
///
/// async fn protected(TypedHeader(auth): TypedHeader<Authorization>) -> String {
///     format!("token: {}", auth.0)
/// }
/// ```
pub struct TypedHeader<T>(pub T);

impl<T> std::ops::Deref for TypedHeader<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl<T: Header + Send> FromRequest for TypedHeader<T> {
    type Rejection = Rejection;

    async fn from_request(
        req: &RivexRequest,
        _state: &Arc<dyn std::any::Any + Send + Sync>,
    ) -> Result<Self, Self::Rejection> {
        let name = T::name();
        let raw = req
            .header(name)
            .ok_or_else(|| Rejection::header(format!("missing header `{}`", name)))?;
        T::parse(raw)
            .map(TypedHeader)
            .map_err(|e| Rejection::header(format!("invalid header `{}`: {}", name, e)))
    }
}

// ── Built-in header types ─────────────────────────────────────────────────────

/// The `Authorization` header value (raw string).
pub struct Authorization(pub String);

impl Header for Authorization {
    fn name() -> &'static str { "authorization" }
    fn parse(v: &str) -> Result<Self, String> { Ok(Authorization(v.to_owned())) }
}

/// Extracts `Authorization: Bearer <token>` and returns the token.
pub struct BearerToken(pub String);

impl Header for BearerToken {
    fn name() -> &'static str { "authorization" }
    fn parse(v: &str) -> Result<Self, String> {
        v.strip_prefix("Bearer ")
            .map(|t| BearerToken(t.to_owned()))
            .ok_or_else(|| "expected `Bearer <token>`".into())
    }
}

/// The `Content-Type` header value.
pub struct ContentType(pub String);

impl Header for ContentType {
    fn name() -> &'static str { "content-type" }
    fn parse(v: &str) -> Result<Self, String> { Ok(ContentType(v.to_owned())) }
}

/// The `X-Request-ID` header value.
pub struct RequestId(pub String);

impl Header for RequestId {
    fn name() -> &'static str { "x-request-id" }
    fn parse(v: &str) -> Result<Self, String> { Ok(RequestId(v.to_owned())) }
}
