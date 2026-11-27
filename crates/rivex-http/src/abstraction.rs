//! HTTP trait interface and abstractions.

/// Top-level HTTP trait.
///
/// The umbrella marker for any HTTP-flavoured value
/// (request, response, header, cookie, ...). Concrete types
/// carry an [`HTTPTrait::http_kind`] so generic code can
/// classify them uniformly.
pub trait HTTPTrait: Send + Sync {
    /// Identifies the HTTP surface
    /// (`"http_request"`, `"http_response"`, `"http_header"`,
    /// `"http_cookie"`, …).
    fn http_kind(&self) -> &'static str;
}
