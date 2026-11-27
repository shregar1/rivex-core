//! HTTP-layer parse helpers re-exported at the crate root for
//! callers (notably the PyO3 bindings in `rivex-python`) that
//! historically referenced them as `rivex_http::parse::*`.
//!
//! Each function is a thin wrapper around the appropriate
//! `rivex_utility` helper, a `uuid` call, or an inlined lookup,
//! so the public surface of `rivex_http` stays consistent with
//! pre-refactor code.

use uuid::Uuid;

/// Coerce a string value to the requested target type
/// (`"int"`, `"float"`, `"bool"`, `"str"`).
pub use rivex_utility::Coerce;

/// Value produced by [`coerce_value`].
pub use rivex_utility::CoercedValue;

/// Coerce a string to a target type. Thin shim over
/// [`rivex_utility::Coerce::to`] that preserves the
/// pre-refactor `rivex_http::parse::coerce_value` signature.
pub fn coerce_value(value: &str, target_type: &str) -> Result<CoercedValue, String> {
    Coerce::to(value, target_type)
}

/// Return the value of the `content-type` header, if present.
/// Lookup is case-insensitive to match the rest of the HTTP stack.
pub fn extract_content_type(headers: &[(String, String)]) -> Option<String> {
    for (name, value) in headers {
        if name.eq_ignore_ascii_case("content-type") {
            return Some(value.clone());
        }
    }
    None
}

/// Generate a fresh UUIDv4 string. Used as the default
/// `X-Request-ID` value when one is not supplied by the client.
pub fn generate_uuid_v4() -> String {
    Uuid::new_v4().to_string()
}

/// Compose an absolute redirect URL from the request's host,
/// path, and (optional) query string. The query string is
/// appended only when non-empty.
pub fn build_redirect_url(path: &str, query_string: &str, host: &str) -> String {
    if query_string.is_empty() {
        format!("https://{host}{path}")
    } else {
        format!("https://{host}{path}?{query_string}")
    }
}

/// Return `true` if the `Host` header matches one of the
/// configured trusted hosts. Supports `*` (allow all) and
/// `<sub>.example.com` suffix wildcards.
pub fn check_trusted_host(host_header: &str, allowed_hosts: &[&str]) -> bool {
    for allowed in allowed_hosts {
        if *allowed == "*" {
            return true;
        }
        if let Some(suffix) = allowed.strip_prefix("*.") {
            if host_header.ends_with(suffix) || host_header == suffix.trim_start_matches('.') {
                return true;
            }
            continue;
        }
        if host_header == *allowed {
            return true;
        }
    }
    false
}

/// RFC 7232 weak/strong ETag comparison for `If-None-Match`.
/// Supports comma-separated lists and the `W/` weak prefix.
pub fn etag_matches(etag: &str, if_none_match: &str) -> bool {
    let etag_clean = etag.trim().trim_start_matches("W/").trim_matches('"');
    for candidate in if_none_match.split(',') {
        let candidate = candidate.trim().trim_start_matches("W/").trim_matches('"');
        if candidate == "*" || candidate == etag_clean {
            return true;
        }
    }
    false
}
