use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Type coercion
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum CoercedValue {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
}

/// Coerce a string value to the given target type (`"int"`, `"float"`, `"bool"`,
/// or `"str"`). Returns an error when the conversion is not possible.
pub fn coerce_value(value: &str, target_type: &str) -> Result<CoercedValue, String> {
    match target_type {
        "int" => value
            .parse::<i64>()
            .map(CoercedValue::Int)
            .map_err(|_| format!("Cannot convert '{}' to int", value)),
        "float" => value
            .parse::<f64>()
            .map(CoercedValue::Float)
            .map_err(|_| format!("Cannot convert '{}' to float", value)),
        "bool" => match value.to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" | "on" => Ok(CoercedValue::Bool(true)),
            "false" | "0" | "no" | "off" | "" => Ok(CoercedValue::Bool(false)),
            _ => Err(format!("Cannot convert '{}' to bool", value)),
        },
        "str" => Ok(CoercedValue::Str(value.to_string())),
        _ => Err(format!("Unknown target type: {}", target_type)),
    }
}

// ---------------------------------------------------------------------------
// Header extraction
// ---------------------------------------------------------------------------

/// Extract the Content-Type value from a list of header tuples (case-insensitive).
pub fn extract_content_type(headers: &[(String, String)]) -> Option<String> {
    for (name, value) in headers {
        if name.eq_ignore_ascii_case("content-type") {
            let ct = match value.find(';') {
                Some(pos) => value[..pos].trim(),
                None => value.trim(),
            };
            if ct.is_empty() {
                return None;
            }
            return Some(ct.to_ascii_lowercase());
        }
    }
    None
}

// ---------------------------------------------------------------------------
// UUID v4 generation
// ---------------------------------------------------------------------------

/// Generate a random UUID v4 using `getrandom`.
pub fn generate_uuid_v4() -> String {
    let mut bytes = [0u8; 16];
    getrandom::getrandom(&mut bytes).unwrap();
    // Set version (4) and variant (RFC 4122) bits.
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{:012x}",
        u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        u16::from_be_bytes([bytes[4], bytes[5]]),
        u16::from_be_bytes([bytes[6], bytes[7]]),
        u16::from_be_bytes([bytes[8], bytes[9]]),
        // 6-byte node as a u64 (upper two bytes zero)
        u64::from_be_bytes([
            0, 0, bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15]
        ]),
    )
}

// ---------------------------------------------------------------------------
// HTTPS redirect
// ---------------------------------------------------------------------------

/// Build an HTTPS redirect URL from individual components.
pub fn build_redirect_url(path: &str, query_string: &str, host: &str) -> String {
    if query_string.is_empty() {
        format!("https://{}{}", host, path)
    } else {
        format!("https://{}{}?{}", host, path, query_string)
    }
}

// ---------------------------------------------------------------------------
// Trusted host check
// ---------------------------------------------------------------------------

/// Check whether the `Host` header value appears in the allowed list.
/// The host header is stripped of an optional port before comparison.
/// An entry of `"*"` in `allowed_hosts` matches everything.
pub fn check_trusted_host(host_header: &str, allowed_hosts: &[&str]) -> bool {
    if allowed_hosts.contains(&"*") {
        return true;
    }
    let host = match host_header.rfind(':') {
        Some(pos) => &host_header[..pos],
        None => host_header,
    };
    allowed_hosts
        .iter()
        .any(|allowed| host.eq_ignore_ascii_case(allowed))
}

// ---------------------------------------------------------------------------
// ETag matching
// ---------------------------------------------------------------------------

/// Check if an `ETag` value matches the `If-None-Match` header.
/// Supports the `*` wildcard and weak/strong comparison (the `W/` prefix is
/// stripped before comparison).
pub fn etag_matches(etag: &str, if_none_match: &str) -> bool {
    let if_none_match = if_none_match.trim();
    if if_none_match == "*" {
        return true;
    }
    let etag_clean = strip_etag_weak(etag);
    for candidate in if_none_match.split(',') {
        let candidate_clean = strip_etag_weak(candidate.trim());
        if candidate_clean == etag_clean {
            return true;
        }
    }
    false
}

fn strip_etag_weak(s: &str) -> &str {
    s.strip_prefix("W/").unwrap_or(s).trim_matches('"').trim()
}

// ---------------------------------------------------------------------------
// Query-string / form-body parsing
// ---------------------------------------------------------------------------

pub fn parse_query_string(qs: &str) -> HashMap<String, Vec<String>> {
    let mut result: HashMap<String, Vec<String>> = HashMap::new();
    if qs.is_empty() {
        return result;
    }
    for pair in qs.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (key, value) = match pair.find('=') {
            Some(pos) => (&pair[..pos], &pair[pos + 1..]),
            None => (pair, ""),
        };
        let key = percent_decode(key);
        let value = percent_decode(value);
        result.entry(key).or_default().push(value);
    }
    result
}

fn percent_decode(input: &str) -> String {
    percent_encoding::percent_decode_str(input)
        .decode_utf8_lossy()
        .into_owned()
}

pub struct BasicCredentials {
    pub username: String,
    pub password: String,
}

pub fn parse_bearer_token(authorization: &str) -> Option<String> {
    let trimmed = authorization.trim();
    let (scheme, rest) = trimmed.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer") || rest.is_empty() {
        return None;
    }
    Some(rest.trim().to_string())
}

pub fn parse_basic_auth(authorization: &str) -> Option<BasicCredentials> {
    let trimmed = authorization.trim();
    let (scheme, encoded) = trimmed.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("basic") || encoded.is_empty() {
        return None;
    }
    let decoded_bytes = crate::crypto::base64_decode(encoded.trim()).ok()?;
    let decoded = String::from_utf8(decoded_bytes).ok()?;
    let (username, password) = match decoded.find(':') {
        Some(pos) => (decoded[..pos].to_string(), decoded[pos + 1..].to_string()),
        None => (decoded, String::new()),
    };
    Some(BasicCredentials { username, password })
}

pub fn extract_client_ip(headers: &[(String, String)], remote_addr: Option<&str>) -> String {
    for (k, v) in headers {
        if k.eq_ignore_ascii_case("x-forwarded-for") {
            let first = v.split(',').next().unwrap_or("").trim();
            if !first.is_empty() {
                return first.to_string();
            }
        }
    }
    for (k, v) in headers {
        if k.eq_ignore_ascii_case("x-real-ip") && !v.is_empty() {
            return v.to_string();
        }
    }
    remote_addr.unwrap_or("127.0.0.1").to_string()
}

pub fn format_sse_event(
    data: &str,
    event: Option<&str>,
    id: Option<&str>,
    retry: Option<u32>,
) -> String {
    let mut lines = Vec::new();
    if let Some(id) = id {
        let sanitized = id.replace(['\n', '\r', '\0'], "");
        lines.push(format!("id: {}", sanitized));
    }
    if let Some(event) = event {
        let sanitized = event.replace(['\n', '\r', '\0'], "");
        lines.push(format!("event: {}", sanitized));
    }
    if let Some(retry) = retry {
        lines.push(format!("retry: {}", retry));
    }
    for line in data.split('\n') {
        lines.push(format!("data: {}", line));
    }
    lines.push(String::new());
    lines.push(String::new());
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    // -- coerce_value -------------------------------------------------------

    #[test]
    fn test_coerce_value_int() {
        assert_eq!(coerce_value("42", "int"), Ok(CoercedValue::Int(42)));
        assert_eq!(coerce_value("-7", "int"), Ok(CoercedValue::Int(-7)));
    }

    #[test]
    fn test_coerce_value_int_invalid() {
        assert!(coerce_value("abc", "int").is_err());
        assert!(coerce_value("3.14", "int").is_err());
    }

    #[test]
    fn test_coerce_value_float() {
        assert_eq!(coerce_value("2.5", "float"), Ok(CoercedValue::Float(2.5)));
        assert_eq!(coerce_value("42", "float"), Ok(CoercedValue::Float(42.0)));
    }

    #[test]
    fn test_coerce_value_float_invalid() {
        assert!(coerce_value("abc", "float").is_err());
    }

    #[test]
    fn test_coerce_value_bool() {
        assert_eq!(coerce_value("true", "bool"), Ok(CoercedValue::Bool(true)));
        assert_eq!(coerce_value("1", "bool"), Ok(CoercedValue::Bool(true)));
        assert_eq!(coerce_value("yes", "bool"), Ok(CoercedValue::Bool(true)));
        assert_eq!(coerce_value("on", "bool"), Ok(CoercedValue::Bool(true)));
        assert_eq!(coerce_value("false", "bool"), Ok(CoercedValue::Bool(false)));
        assert_eq!(coerce_value("0", "bool"), Ok(CoercedValue::Bool(false)));
        assert_eq!(coerce_value("no", "bool"), Ok(CoercedValue::Bool(false)));
        assert_eq!(coerce_value("off", "bool"), Ok(CoercedValue::Bool(false)));
        assert_eq!(coerce_value("", "bool"), Ok(CoercedValue::Bool(false)));
    }

    #[test]
    fn test_coerce_value_bool_invalid() {
        assert!(coerce_value("maybe", "bool").is_err());
    }

    #[test]
    fn test_coerce_value_str() {
        assert_eq!(
            coerce_value("hello", "str"),
            Ok(CoercedValue::Str("hello".to_string()))
        );
    }

    #[test]
    fn test_coerce_value_unknown_type() {
        assert!(coerce_value("hello", "list").is_err());
    }

    // -- extract_content_type -----------------------------------------------

    #[test]
    fn test_extract_content_type_simple() {
        let headers = vec![("Content-Type".to_string(), "application/json".to_string())];
        assert_eq!(
            extract_content_type(&headers),
            Some("application/json".to_string())
        );
    }

    #[test]
    fn test_extract_content_type_with_charset() {
        let headers = vec![(
            "content-type".to_string(),
            "text/html; charset=utf-8".to_string(),
        )];
        assert_eq!(
            extract_content_type(&headers),
            Some("text/html".to_string())
        );
    }

    #[test]
    fn test_extract_content_type_missing() {
        let headers = vec![("Accept".to_string(), "text/html".to_string())];
        assert_eq!(extract_content_type(&headers), None);
    }

    #[test]
    fn test_extract_content_type_case_insensitive() {
        let headers = vec![("CONTENT-TYPE".to_string(), "Application/JSON".to_string())];
        assert_eq!(
            extract_content_type(&headers),
            Some("application/json".to_string())
        );
    }

    // -- generate_uuid_v4 ---------------------------------------------------

    #[test]
    fn test_generate_uuid_v4_format() {
        let uuid = generate_uuid_v4();
        assert_eq!(uuid.len(), 36);
        let parts: Vec<&str> = uuid.split('-').collect();
        assert_eq!(parts.len(), 5);
        assert_eq!(parts[0].len(), 8);
        assert_eq!(parts[1].len(), 4);
        assert_eq!(parts[2].len(), 4);
        assert_eq!(parts[3].len(), 4);
        assert_eq!(parts[4].len(), 12);
    }

    #[test]
    fn test_generate_uuid_v4_version_bits() {
        let uuid = generate_uuid_v4();
        // The 13th hex character must be '4' (version nibble).
        let chars: Vec<char> = uuid.chars().collect();
        assert_eq!(chars[14], '4');
    }

    #[test]
    fn test_generate_uuid_v4_uniqueness() {
        let a = generate_uuid_v4();
        let b = generate_uuid_v4();
        assert_ne!(a, b);
    }

    // -- build_redirect_url -------------------------------------------------

    #[test]
    fn test_build_redirect_url_no_query() {
        assert_eq!(
            build_redirect_url("/foo", "", "example.com"),
            "https://example.com/foo"
        );
    }

    #[test]
    fn test_build_redirect_url_with_query() {
        assert_eq!(
            build_redirect_url("/search", "q=rust", "example.com"),
            "https://example.com/search?q=rust"
        );
    }

    // -- check_trusted_host -------------------------------------------------

    #[test]
    fn test_check_trusted_host_exact() {
        assert!(check_trusted_host("example.com", &["example.com"]));
    }

    #[test]
    fn test_check_trusted_host_with_port() {
        assert!(check_trusted_host("example.com:8080", &["example.com"]));
    }

    #[test]
    fn test_check_trusted_host_wildcard() {
        assert!(check_trusted_host("anything.test", &["*"]));
    }

    #[test]
    fn test_check_trusted_host_not_allowed() {
        assert!(!check_trusted_host("evil.com", &["example.com"]));
    }

    #[test]
    fn test_check_trusted_host_case_insensitive() {
        assert!(check_trusted_host("Example.COM", &["example.com"]));
    }

    // -- etag_matches -------------------------------------------------------

    #[test]
    fn test_etag_matches_exact() {
        assert!(etag_matches("\"abc\"", "\"abc\""));
    }

    #[test]
    fn test_etag_matches_wildcard() {
        assert!(etag_matches("\"abc\"", "*"));
    }

    #[test]
    fn test_etag_matches_weak() {
        assert!(etag_matches("W/\"abc\"", "W/\"abc\""));
    }

    #[test]
    fn test_etag_matches_multi() {
        assert!(etag_matches("\"b\"", "\"a\", \"b\", \"c\""));
    }

    #[test]
    fn test_etag_no_match() {
        assert!(!etag_matches("\"x\"", "\"a\", \"b\""));
    }

    // -- parse_query_string -------------------------------------------------

    #[test]
    fn test_parse_query_string_simple() {
        let qs = parse_query_string("a=1&b=2");
        assert_eq!(qs["a"], vec!["1"]);
        assert_eq!(qs["b"], vec!["2"]);
    }

    #[test]
    fn test_parse_query_string_multi_value() {
        let qs = parse_query_string("a=1&a=2&a=3");
        assert_eq!(qs["a"], vec!["1", "2", "3"]);
    }

    #[test]
    fn test_parse_query_string_encoded() {
        let qs = parse_query_string("name=hello%20world&key=a%26b");
        assert_eq!(qs["name"], vec!["hello world"]);
        assert_eq!(qs["key"], vec!["a&b"]);
    }

    #[test]
    fn test_parse_query_string_empty() {
        let qs = parse_query_string("");
        assert!(qs.is_empty());
    }

    #[test]
    fn test_parse_query_string_no_value() {
        let qs = parse_query_string("flag");
        assert_eq!(qs["flag"], vec![""]);
    }

    #[test]
    fn test_parse_bearer_token() {
        assert_eq!(
            parse_bearer_token("Bearer abc123"),
            Some("abc123".to_string())
        );
        assert_eq!(parse_bearer_token("bearer xyz"), Some("xyz".to_string()));
        assert_eq!(parse_bearer_token("Basic abc"), None);
        assert_eq!(parse_bearer_token("Bearer "), None);
    }

    #[test]
    fn test_parse_basic_auth() {
        let creds = parse_basic_auth("Basic dXNlcjpwYXNz").unwrap();
        assert_eq!(creds.username, "user");
        assert_eq!(creds.password, "pass");
    }

    #[test]
    fn test_parse_basic_auth_no_password() {
        let creds = parse_basic_auth("Basic dXNlcg==").unwrap();
        assert_eq!(creds.username, "user");
        assert_eq!(creds.password, "");
    }

    #[test]
    fn test_parse_basic_auth_invalid() {
        assert!(parse_basic_auth("Bearer token").is_none());
        assert!(parse_basic_auth("Basic !!!").is_none());
    }

    #[test]
    fn test_extract_client_ip_forwarded() {
        let headers = vec![(
            "x-forwarded-for".to_string(),
            "1.2.3.4, 5.6.7.8".to_string(),
        )];
        assert_eq!(extract_client_ip(&headers, None), "1.2.3.4");
    }

    #[test]
    fn test_extract_client_ip_real_ip() {
        let headers = vec![("x-real-ip".to_string(), "9.8.7.6".to_string())];
        assert_eq!(extract_client_ip(&headers, None), "9.8.7.6");
    }

    #[test]
    fn test_extract_client_ip_remote() {
        let headers: Vec<(String, String)> = vec![];
        assert_eq!(extract_client_ip(&headers, Some("10.0.0.1")), "10.0.0.1");
    }

    #[test]
    fn test_extract_client_ip_default() {
        let headers: Vec<(String, String)> = vec![];
        assert_eq!(extract_client_ip(&headers, None), "127.0.0.1");
    }

    #[test]
    fn test_format_sse_event_simple() {
        let event = format_sse_event("hello", None, None, None);
        assert_eq!(event, "data: hello\n\n");
    }

    #[test]
    fn test_format_sse_event_full() {
        let event = format_sse_event("payload", Some("msg"), Some("42"), Some(3000));
        assert!(event.contains("id: 42\n"));
        assert!(event.contains("event: msg\n"));
        assert!(event.contains("retry: 3000\n"));
        assert!(event.contains("data: payload\n"));
    }

    #[test]
    fn test_format_sse_event_multiline_data() {
        let event = format_sse_event("line1\nline2", None, None, None);
        assert!(event.contains("data: line1\n"));
        assert!(event.contains("data: line2\n"));
    }
}
