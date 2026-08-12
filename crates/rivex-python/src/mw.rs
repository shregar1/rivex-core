//! Middleware utilities — rate limiter, IP/CIDR matching, ETag generation,
//! request body hashing, and content negotiation.
//!
//! All CPU-bound operations release the GIL via `py.allow_threads`.

use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Instant;

// =========================================================================
// Rate Limiter (Token Bucket)
// =========================================================================

/// Internal token bucket state for a single key.
struct Bucket {
    tokens: f64,
    last: Instant,
}

/// A concurrent token-bucket rate limiter.
///
/// Each key (e.g. IP address, user ID) gets its own bucket.
/// The bucket refills at `rate` tokens per second, up to `burst` maximum.
#[pyclass]
struct RateLimiter {
    rate: f64,
    burst: f64,
    buckets: Arc<dashmap::DashMap<String, Bucket>>,
}

#[pymethods]
impl RateLimiter {
    /// Create a new rate limiter.
    ///
    /// `rate` — tokens refilled per second.
    /// `burst` — maximum tokens that can accumulate.
    #[new]
    #[pyo3(signature = (rate, burst))]
    fn new(rate: f64, burst: u32) -> Self {
        Self {
            rate,
            burst: burst as f64,
            buckets: Arc::new(dashmap::DashMap::new()),
        }
    }

    /// Check if a request from `key` is allowed (consumes 1 token).
    ///
    /// Returns `True` if allowed, `False` if rate-limited.
    #[pyo3(signature = (key))]
    fn check(&self, key: String) -> bool {
        self.check_n(key, 1)
    }

    /// Check if `n` tokens are available for `key` and consume them.
    #[pyo3(signature = (key, n))]
    fn check_n(&self, key: String, n: u32) -> bool {
        let now = Instant::now();
        let cost = n as f64;

        let mut entry = self.buckets.entry(key).or_insert_with(|| Bucket {
            tokens: self.burst,
            last: now,
        });

        let bucket = entry.value_mut();
        let elapsed = now.duration_since(bucket.last).as_secs_f64();
        bucket.tokens = (bucket.tokens + elapsed * self.rate).min(self.burst);
        bucket.last = now;

        if bucket.tokens >= cost {
            bucket.tokens -= cost;
            true
        } else {
            false
        }
    }

    /// Get remaining tokens for `key` (without consuming any).
    #[pyo3(signature = (key))]
    fn remaining(&self, key: String) -> f64 {
        let now = Instant::now();
        match self.buckets.get(&key) {
            Some(entry) => {
                let elapsed = now.duration_since(entry.last).as_secs_f64();
                (entry.tokens + elapsed * self.rate).min(self.burst)
            }
            None => self.burst,
        }
    }

    /// Time in seconds until `key` gets 1 token back (0.0 if already available).
    #[pyo3(signature = (key))]
    fn retry_after(&self, key: String) -> f64 {
        let now = Instant::now();
        match self.buckets.get(&key) {
            Some(entry) => {
                let elapsed = now.duration_since(entry.last).as_secs_f64();
                let current = (entry.tokens + elapsed * self.rate).min(self.burst);
                if current >= 1.0 {
                    0.0
                } else {
                    (1.0 - current) / self.rate
                }
            }
            None => 0.0,
        }
    }

    /// Reset the bucket for `key` (restores to full burst capacity).
    #[pyo3(signature = (key))]
    fn reset(&self, key: String) {
        self.buckets.remove(&key);
    }

    /// Clear all buckets.
    fn clear(&self) {
        self.buckets.clear();
    }

    /// Number of tracked keys.
    fn len(&self) -> usize {
        self.buckets.len()
    }

    fn __repr__(&self) -> String {
        format!(
            "RateLimiter(rate={}, burst={}, keys={})",
            self.rate,
            self.burst,
            self.buckets.len()
        )
    }
}

// =========================================================================
// IP / CIDR Matching
// =========================================================================

/// Check if an IP address is within a CIDR range.
///
///     ip_in_cidr("192.168.1.50", "192.168.1.0/24")  # True
///     ip_in_cidr("10.0.0.1", "192.168.0.0/16")       # False
#[pyfunction]
#[pyo3(signature = (ip, cidr))]
fn ip_in_cidr(py: Python<'_>, ip: String, cidr: String) -> PyResult<bool> {
    py.allow_threads(|| {
        let addr: IpAddr = ip
            .parse()
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("invalid IP: {}", e)))?;
        let network: ipnet::IpNet = cidr
            .parse()
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("invalid CIDR: {}", e)))?;
        Ok(network.contains(&addr))
    })
}

/// Check if an IP address matches any CIDR in a list.
///
///     ip_in_cidrs("10.0.0.5", ["10.0.0.0/8", "172.16.0.0/12"])  # True
#[pyfunction]
#[pyo3(signature = (ip, cidrs))]
fn ip_in_cidrs(py: Python<'_>, ip: String, cidrs: Vec<String>) -> PyResult<bool> {
    py.allow_threads(|| {
        let addr: IpAddr = ip
            .parse()
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("invalid IP: {}", e)))?;
        for cidr_str in &cidrs {
            let network: ipnet::IpNet = cidr_str.parse().map_err(|e| {
                pyo3::exceptions::PyValueError::new_err(format!("invalid CIDR '{}': {}", cidr_str, e))
            })?;
            if network.contains(&addr) {
                return Ok(true);
            }
        }
        Ok(false)
    })
}

/// Parse a CIDR string into its components.
///
/// Returns: `{"network": "192.168.1.0", "prefix_len": 24,
///            "first": "192.168.1.0", "last": "192.168.1.255",
///            "is_ipv6": false}`
#[pyfunction]
#[pyo3(signature = (cidr))]
fn parse_cidr(py: Python<'_>, cidr: String) -> PyResult<PyObject> {
    let network: ipnet::IpNet = cidr
        .parse()
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("invalid CIDR: {}", e)))?;

    let dict = PyDict::new_bound(py);
    dict.set_item("network", network.network().to_string())?;
    dict.set_item("prefix_len", network.prefix_len())?;
    use ipnet::IpNet;
    match network {
        IpNet::V4(v4) => {
            dict.set_item("first", v4.network().to_string())?;
            dict.set_item("last", v4.broadcast().to_string())?;
            dict.set_item("is_ipv6", false)?;
        }
        IpNet::V6(v6) => {
            dict.set_item("first", v6.network().to_string())?;
            // IPv6 doesn't have broadcast, use last address
            let hosts = v6.hosts();
            dict.set_item("last", hosts.last().map(|a| a.to_string()).unwrap_or_default())?;
            dict.set_item("is_ipv6", true)?;
        }
    }
    Ok(dict.into())
}

/// Check if an IP is a private/reserved address (RFC 1918 + loopback + link-local).
#[pyfunction]
#[pyo3(signature = (ip))]
fn is_private_ip(py: Python<'_>, ip: String) -> PyResult<bool> {
    py.allow_threads(|| {
        let addr: IpAddr = ip
            .parse()
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("invalid IP: {}", e)))?;
        Ok(match addr {
            IpAddr::V4(v4) => {
                v4.is_private()
                    || v4.is_loopback()
                    || v4.is_link_local()
                    || v4.is_unspecified()
                    || v4.octets()[0] == 100 && (v4.octets()[1] & 0xc0) == 64 // 100.64.0.0/10 (CGNAT)
            }
            IpAddr::V6(v6) => v6.is_loopback() || v6.is_unspecified(),
        })
    })
}

// =========================================================================
// ETag Generation
// =========================================================================

/// Generate a CRC32 ETag for response data.
///
/// Returns a strong ETag string: `"\"a1b2c3d4\""` (8 hex chars).
/// CRC32 is extremely fast but not collision-resistant — use for caching only.
#[pyfunction]
#[pyo3(signature = (data))]
fn etag_crc32(py: Python<'_>, data: Vec<u8>) -> String {
    py.allow_threads(|| {
        let checksum = crc32fast::hash(&data);
        format!("\"{}\"", format!("{:08x}", checksum))
    })
}

/// Generate an xxHash64 ETag for response data.
///
/// Returns a strong ETag string: `"\"a1b2c3d4e5f6a7b8\""` (16 hex chars).
/// xxHash is very fast with better distribution than CRC32.
#[pyfunction]
#[pyo3(signature = (data))]
fn etag_xxhash(py: Python<'_>, data: Vec<u8>) -> String {
    py.allow_threads(|| {
        let hash = xxhash_rust::xxh3::xxh3_64(&data);
        format!("\"{}\"", format!("{:016x}", hash))
    })
}

/// Generate a weak ETag: `W/"a1b2c3d4"`.
///
/// Weak ETags indicate semantic equivalence, not byte-for-byte identity.
#[pyfunction]
#[pyo3(signature = (data))]
fn etag_weak(py: Python<'_>, data: Vec<u8>) -> String {
    py.allow_threads(|| {
        let checksum = crc32fast::hash(&data);
        format!("W/\"{}\"", format!("{:08x}", checksum))
    })
}

/// Check if two ETag values match (handles weak comparison per RFC 7232).
///
/// `strong` — if True, use strong comparison (both must be strong ETags).
///            if False, use weak comparison (ignores W/ prefix).
#[pyfunction]
#[pyo3(signature = (etag1, etag2, strong = false))]
fn etag_match(py: Python<'_>, etag1: String, etag2: String, strong: bool) -> bool {
    py.allow_threads(|| {
        if strong {
            // Strong comparison: must not be weak, must be identical
            if etag1.starts_with("W/") || etag2.starts_with("W/") {
                return false;
            }
            etag1 == etag2
        } else {
            // Weak comparison: strip W/ prefix, compare opaque tags
            let t1 = etag1.strip_prefix("W/").unwrap_or(&etag1);
            let t2 = etag2.strip_prefix("W/").unwrap_or(&etag2);
            t1 == t2
        }
    })
}

// =========================================================================
// Request Body Hash
// =========================================================================

/// Compute SHA-256 hex digest of a request body.
///
/// Commonly used for webhook signature verification (e.g. GitHub, Stripe).
#[pyfunction]
#[pyo3(signature = (body))]
fn body_sha256(py: Python<'_>, body: Vec<u8>) -> String {
    use sha2::Digest;
    py.allow_threads(|| {
        let hash = sha2::Sha256::digest(&body);
        hex_encode(&hash)
    })
}

/// Verify a request body against an expected SHA-256 hex digest.
///
/// Uses constant-time comparison to prevent timing attacks.
#[pyfunction]
#[pyo3(signature = (body, expected_hex))]
fn body_sha256_verify(py: Python<'_>, body: Vec<u8>, expected_hex: String) -> bool {
    use sha2::Digest;
    py.allow_threads(|| {
        let hash = sha2::Sha256::digest(&body);
        let computed = hex_encode(&hash);
        constant_time_eq(computed.as_bytes(), expected_hex.as_bytes())
    })
}

/// Compute a webhook signature: `sha256=<HMAC-SHA256 hex>`.
///
/// Compatible with GitHub webhook format. Uses the secret as HMAC key.
#[pyfunction]
#[pyo3(signature = (secret, body))]
fn webhook_sign(py: Python<'_>, secret: Vec<u8>, body: Vec<u8>) -> String {
    use hmac::{Hmac, Mac};
    type HmacSha256 = Hmac<sha2::Sha256>;
    py.allow_threads(|| {
        let mut mac =
            <HmacSha256 as Mac>::new_from_slice(&secret).expect("HMAC accepts any key length");
        mac.update(&body);
        let result = mac.finalize().into_bytes();
        format!("sha256={}", hex_encode(&result))
    })
}

/// Verify a webhook signature (`sha256=<hex>`) against a body and secret.
///
/// Constant-time comparison to prevent timing attacks.
#[pyfunction]
#[pyo3(signature = (secret, body, signature))]
fn webhook_verify_simple(py: Python<'_>, secret: Vec<u8>, body: Vec<u8>, signature: String) -> bool {
    use hmac::{Hmac, Mac};
    type HmacSha256 = Hmac<sha2::Sha256>;
    py.allow_threads(|| {
        let hex_part = signature.strip_prefix("sha256=").unwrap_or(&signature);
        let mut mac =
            <HmacSha256 as Mac>::new_from_slice(&secret).expect("HMAC accepts any key length");
        mac.update(&body);
        let result = mac.finalize().into_bytes();
        let computed = hex_encode(&result);
        constant_time_eq(computed.as_bytes(), hex_part.as_bytes())
    })
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

// =========================================================================
// Content Negotiation
// =========================================================================

/// Parse an HTTP Accept header into a sorted list of `(media_type, quality)`.
///
/// Results are sorted by quality (highest first), then by specificity.
///
///     parse_accept("text/html, application/json;q=0.9, */*;q=0.1")
///     # [("text/html", 1.0), ("application/json", 0.9), ("*/*", 0.1)]
#[pyfunction]
#[pyo3(signature = (header))]
fn parse_accept(py: Python<'_>, header: String) -> Vec<(String, f64)> {
    py.allow_threads(|| {
        let mut items: Vec<(String, f64)> = header
            .split(',')
            .filter_map(|part| {
                let part = part.trim();
                if part.is_empty() {
                    return None;
                }
                let (media, params) = part.split_once(';').unwrap_or((part, ""));
                let media = media.trim().to_lowercase();
                let quality = params
                    .split(';')
                    .find_map(|p| {
                        let p = p.trim();
                        if let Some(q) = p.strip_prefix("q=") {
                            q.trim().parse::<f64>().ok()
                        } else {
                            None
                        }
                    })
                    .unwrap_or(1.0);
                Some((media, quality))
            })
            .collect();

        // Sort by quality descending, then by specificity
        items.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| specificity(&b.0).cmp(&specificity(&a.0)))
        });
        items
    })
}

fn specificity(media: &str) -> u8 {
    if media == "*/*" {
        0
    } else if media.ends_with("/*") {
        1
    } else {
        2
    }
}

/// Negotiate the best content type from available options against an Accept header.
///
///     negotiate_content_type(
///         "text/html, application/json;q=0.9",
///         ["application/json", "text/html"]
///     )
///     # "text/html"
#[pyfunction]
#[pyo3(signature = (accept_header, available))]
fn negotiate_content_type(
    py: Python<'_>,
    accept_header: String,
    available: Vec<String>,
) -> Option<String> {
    py.allow_threads(|| {
        let mut accepted: Vec<(String, f64)> = accept_header
            .split(',')
            .filter_map(|part| {
                let part = part.trim();
                if part.is_empty() {
                    return None;
                }
                let (media, params) = part.split_once(';').unwrap_or((part, ""));
                let media = media.trim().to_lowercase();
                let quality = params
                    .split(';')
                    .find_map(|p| {
                        let p = p.trim();
                        p.strip_prefix("q=")?.trim().parse::<f64>().ok()
                    })
                    .unwrap_or(1.0);
                Some((media, quality))
            })
            .collect();

        accepted.sort_by(|a, b| {
            b.1.partial_cmp(&a.1)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| specificity(&b.0).cmp(&specificity(&a.0)))
        });

        for (accepted_type, q) in &accepted {
            if *q <= 0.0 {
                continue;
            }
            for avail in &available {
                let avail_lower = avail.to_lowercase();
                if accepted_type == &avail_lower {
                    return Some(avail.clone());
                }
                // Wildcard matching
                if accepted_type == "*/*" {
                    return Some(avail.clone());
                }
                if accepted_type.ends_with("/*") {
                    let prefix = &accepted_type[..accepted_type.len() - 1];
                    if avail_lower.starts_with(prefix) {
                        return Some(avail.clone());
                    }
                }
            }
        }
        None
    })
}

/// Parse an Accept-Language header into sorted `(language, quality)` pairs.
///
///     parse_accept_language("en-US,en;q=0.9,fr;q=0.8")
///     # [("en-us", 1.0), ("en", 0.9), ("fr", 0.8)]
#[pyfunction]
#[pyo3(signature = (header))]
fn parse_accept_language(py: Python<'_>, header: String) -> Vec<(String, f64)> {
    py.allow_threads(|| {
        let mut items: Vec<(String, f64)> = header
            .split(',')
            .filter_map(|part| {
                let part = part.trim();
                if part.is_empty() {
                    return None;
                }
                let (lang, params) = part.split_once(';').unwrap_or((part, ""));
                let lang = lang.trim().to_lowercase();
                let quality = params
                    .split(';')
                    .find_map(|p| {
                        let p = p.trim();
                        p.strip_prefix("q=")?.trim().parse::<f64>().ok()
                    })
                    .unwrap_or(1.0);
                Some((lang, quality))
            })
            .collect();

        items.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        items
    })
}

/// Negotiate the best language from available options against Accept-Language.
#[pyfunction]
#[pyo3(signature = (accept_header, available))]
fn negotiate_language(
    py: Python<'_>,
    accept_header: String,
    available: Vec<String>,
) -> Option<String> {
    py.allow_threads(|| {
        let mut accepted: Vec<(String, f64)> = accept_header
            .split(',')
            .filter_map(|part| {
                let part = part.trim();
                if part.is_empty() {
                    return None;
                }
                let (lang, params) = part.split_once(';').unwrap_or((part, ""));
                let lang = lang.trim().to_lowercase();
                let quality = params
                    .split(';')
                    .find_map(|p| {
                        let p = p.trim();
                        p.strip_prefix("q=")?.trim().parse::<f64>().ok()
                    })
                    .unwrap_or(1.0);
                Some((lang, quality))
            })
            .collect();

        accepted.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        for (lang, q) in &accepted {
            if *q <= 0.0 {
                continue;
            }
            for avail in &available {
                let avail_lower = avail.to_lowercase();
                if lang == &avail_lower {
                    return Some(avail.clone());
                }
                // Prefix matching: "en" matches "en-US"
                if lang == "*" {
                    return Some(avail.clone());
                }
                if avail_lower.starts_with(lang.as_str())
                    && avail_lower.as_bytes().get(lang.len()) == Some(&b'-')
                {
                    return Some(avail.clone());
                }
                // Also: "en-us" matches "en"
                if lang.starts_with(avail_lower.as_str())
                    && lang.as_bytes().get(avail_lower.len()) == Some(&b'-')
                {
                    return Some(avail.clone());
                }
            }
        }
        None
    })
}

// =========================================================================
// Security headers builder (migrated from Middleware.middleware.SecurityHeadersMiddleware)
// =========================================================================

#[pyfunction]
#[pyo3(signature = (hsts=true, hsts_max_age=31536000, hsts_include_subdomains=true, content_type_nosniff=true, frame_options="DENY", xss_protection=true, referrer_policy="strict-origin-when-cross-origin"))]
fn build_security_headers(
    hsts: bool,
    hsts_max_age: u32,
    hsts_include_subdomains: bool,
    content_type_nosniff: bool,
    frame_options: Option<&str>,
    xss_protection: bool,
    referrer_policy: Option<&str>,
) -> Vec<(String, String)> {
    let mut headers: Vec<(String, String)> = Vec::with_capacity(5);
    if hsts {
        let mut val = format!("max-age={}", hsts_max_age);
        if hsts_include_subdomains {
            val.push_str("; includeSubDomains");
        }
        headers.push(("strict-transport-security".into(), val));
    }
    if content_type_nosniff {
        headers.push(("x-content-type-options".into(), "nosniff".into()));
    }
    if let Some(fo) = frame_options {
        headers.push(("x-frame-options".into(), fo.to_string()));
    }
    if xss_protection {
        headers.push(("x-xss-protection".into(), "1; mode=block".into()));
    }
    if let Some(rp) = referrer_policy {
        headers.push(("referrer-policy".into(), rp.to_string()));
    }
    headers
}

// =========================================================================
// Module registration
// =========================================================================

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Rate limiter
    m.add_class::<RateLimiter>()?;
    // IP / CIDR
    m.add_function(wrap_pyfunction!(ip_in_cidr, m)?)?;
    m.add_function(wrap_pyfunction!(ip_in_cidrs, m)?)?;
    m.add_function(wrap_pyfunction!(parse_cidr, m)?)?;
    m.add_function(wrap_pyfunction!(is_private_ip, m)?)?;
    // ETag
    m.add_function(wrap_pyfunction!(etag_crc32, m)?)?;
    m.add_function(wrap_pyfunction!(etag_xxhash, m)?)?;
    m.add_function(wrap_pyfunction!(etag_weak, m)?)?;
    m.add_function(wrap_pyfunction!(etag_match, m)?)?;
    // Body hash / Webhook
    m.add_function(wrap_pyfunction!(body_sha256, m)?)?;
    m.add_function(wrap_pyfunction!(body_sha256_verify, m)?)?;
    m.add_function(wrap_pyfunction!(webhook_sign, m)?)?;
    m.add_function(wrap_pyfunction!(webhook_verify_simple, m)?)?;
    // Content negotiation
    m.add_function(wrap_pyfunction!(parse_accept, m)?)?;
    m.add_function(wrap_pyfunction!(negotiate_content_type, m)?)?;
    m.add_function(wrap_pyfunction!(parse_accept_language, m)?)?;
    m.add_function(wrap_pyfunction!(negotiate_language, m)?)?;
    // Security headers (migrated from Python SecurityHeadersMiddleware)
    m.add_function(wrap_pyfunction!(build_security_headers, m)?)?;
    Ok(())
}
