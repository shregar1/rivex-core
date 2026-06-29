use base64ct::{Base64, Base64UrlUnpadded, Encoding};
use hmac::{Hmac, Mac};
use md5::Md5;
use sha2::Sha256;
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

// ---------------------------------------------------------------------------
// HMAC-SHA256 primitives
// ---------------------------------------------------------------------------

pub fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = HmacSha256::new_from_slice(key).unwrap();
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

pub fn hmac_sha256_hex(key: &[u8], data: &[u8]) -> String {
    let bytes = hmac_sha256(key, data);
    hex_encode(&bytes)
}

pub fn hmac_sha256_verify(key: &[u8], data: &[u8], signature: &[u8]) -> bool {
    let mut mac = HmacSha256::new_from_slice(key).unwrap();
    mac.update(data);
    mac.verify_slice(signature).is_ok()
}

pub fn constant_time_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut result: u8 = 0;
    for (x, y) in a.bytes().zip(b.bytes()) {
        result |= x ^ y;
    }
    result == 0
}

// ---------------------------------------------------------------------------
// Base64url (RFC 7515)
// ---------------------------------------------------------------------------

pub fn base64url_encode(data: &[u8]) -> String {
    let mut buf = vec![0u8; data.len() * 2 + 4];
    let encoded = Base64UrlUnpadded::encode(data, &mut buf).unwrap();
    encoded.to_string()
}

pub fn base64url_decode(data: &str) -> Result<Vec<u8>, String> {
    let mut buf = vec![0u8; data.len()];
    let decoded = Base64UrlUnpadded::decode(data, &mut buf).map_err(|e| e.to_string())?;
    Ok(decoded.to_vec())
}

pub fn base64_encode(data: &[u8]) -> String {
    let mut buf = vec![0u8; data.len() * 2 + 4];
    let encoded = Base64::encode(data, &mut buf).unwrap();
    encoded.to_string()
}

pub fn base64_decode(data: &str) -> Result<Vec<u8>, String> {
    let mut buf = vec![0u8; data.len()];
    if let Ok(decoded) = Base64::decode(data, &mut buf) {
        return Ok(decoded.to_vec());
    }
    let trimmed = data.trim_end_matches('=');
    let mut buf2 = vec![0u8; trimmed.len()];
    let decoded = Base64UrlUnpadded::decode(trimmed, &mut buf2).map_err(|e| e.to_string())?;
    Ok(decoded.to_vec())
}

// ---------------------------------------------------------------------------
// MD5 (for ETag generation)
// ---------------------------------------------------------------------------

pub fn md5_hex(data: &[u8]) -> String {
    use md5::Digest;
    let mut hasher = Md5::new();
    hasher.update(data);
    hex_encode(&hasher.finalize())
}

// ---------------------------------------------------------------------------
// Random bytes
// ---------------------------------------------------------------------------

pub fn random_bytes(len: usize) -> Vec<u8> {
    let mut buf = vec![0u8; len];
    getrandom::getrandom(&mut buf).unwrap();
    buf
}

// ---------------------------------------------------------------------------
// JWT (HS256 only)
// ---------------------------------------------------------------------------

#[derive(Debug)]
pub enum JwtError {
    InvalidToken(String),
    ExpiredToken,
    UnsupportedAlgorithm(String),
}

impl std::fmt::Display for JwtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JwtError::InvalidToken(msg) => write!(f, "{}", msg),
            JwtError::ExpiredToken => write!(f, "Token has expired"),
            JwtError::UnsupportedAlgorithm(alg) => {
                write!(f, "Unsupported algorithm: {}", alg)
            }
        }
    }
}

pub fn jwt_encode(
    payload_json: &str,
    secret: &str,
    expires_in: Option<u64>,
) -> Result<String, JwtError> {
    let header = r#"{"alg":"HS256","typ":"JWT"}"#;

    let payload = if let Some(exp_secs) = expires_in {
        let exp = now_secs() + exp_secs;
        let mut p: serde_json::Value = serde_json::from_str(payload_json)
            .map_err(|e| JwtError::InvalidToken(e.to_string()))?;
        p.as_object_mut()
            .ok_or_else(|| JwtError::InvalidToken("payload must be object".into()))?
            .insert("exp".into(), serde_json::Value::from(exp));
        serde_json::to_string(&p).unwrap()
    } else {
        payload_json.to_string()
    };

    let h = base64url_encode(header.as_bytes());
    let p = base64url_encode(payload.as_bytes());
    let signing_input = format!("{}.{}", h, p);
    let sig = hmac_sha256(secret.as_bytes(), signing_input.as_bytes());
    let s = base64url_encode(&sig);
    Ok(format!("{}.{}", signing_input, s))
}

pub fn jwt_decode(token: &str, secret: &str, verify: bool) -> Result<String, JwtError> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(JwtError::InvalidToken(
            "Token must have exactly three segments".into(),
        ));
    }

    let (header_seg, payload_seg, sig_seg) = (parts[0], parts[1], parts[2]);

    if verify {
        let signing_input = format!("{}.{}", header_seg, payload_seg);
        let expected = hmac_sha256(secret.as_bytes(), signing_input.as_bytes());
        let actual = base64url_decode(sig_seg)
            .map_err(|e| JwtError::InvalidToken(format!("Invalid signature encoding: {}", e)))?;
        if !hmac_sha256_verify(secret.as_bytes(), signing_input.as_bytes(), &actual) {
            let _ = expected;
            return Err(JwtError::InvalidToken(
                "Signature verification failed".into(),
            ));
        }
    }

    let payload_bytes = base64url_decode(payload_seg)
        .map_err(|e| JwtError::InvalidToken(format!("Invalid payload: {}", e)))?;
    let payload_str = String::from_utf8(payload_bytes)
        .map_err(|e| JwtError::InvalidToken(format!("Invalid payload UTF-8: {}", e)))?;

    if verify {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&payload_str) {
            if let Some(exp) = val.get("exp").and_then(|v| v.as_u64()) {
                if exp < now_secs() {
                    return Err(JwtError::ExpiredToken);
                }
            }
        }
    }

    Ok(payload_str)
}

// ---------------------------------------------------------------------------
// Session signing (base64 + HMAC-SHA256)
// ---------------------------------------------------------------------------

pub fn session_sign(data: &[u8], secret: &[u8]) -> String {
    let encoded = base64_encode(data);
    let sig = hmac_sha256_hex(secret, data);
    format!("{}.{}", encoded, sig)
}

pub fn session_verify(token: &str, secret: &[u8]) -> Option<Vec<u8>> {
    let dot = token.rfind('.')?;
    let encoded = &token[..dot];
    let sig = &token[dot + 1..];
    let data = base64_decode(encoded).ok()?;
    let expected = hmac_sha256_hex(secret, &data);
    if constant_time_eq(sig, &expected) {
        Some(data)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// CSRF token generation
// ---------------------------------------------------------------------------

pub fn csrf_generate_token(secret: &[u8]) -> String {
    let raw = random_bytes(32);
    hmac_sha256_hex(secret, &raw)
}

// ---------------------------------------------------------------------------
// Webhook signature verification
// ---------------------------------------------------------------------------

/// Verify a generic HMAC-SHA256 webhook signature.
/// Compares the hex-encoded signature against the HMAC-SHA256 digest of the payload.
pub fn webhook_verify_generic(payload: &[u8], signature: &str, secret: &[u8]) -> bool {
    let expected = hmac_sha256_hex(secret, payload);
    constant_time_eq(&expected, signature)
}

/// Verify a GitHub webhook signature (`X-Hub-Signature-256: sha256=<hex>`).
/// Extracts the hex digest after the `sha256=` prefix and compares.
pub fn webhook_verify_github(payload: &[u8], signature: &str, secret: &[u8]) -> bool {
    let sig_hex = signature.strip_prefix("sha256=").unwrap_or(signature);
    let expected = hmac_sha256_hex(secret, payload);
    constant_time_eq(&expected, sig_hex)
}

/// Verify a Stripe webhook signature (`Stripe-Signature: t=<ts>,v1=<hex>,...`).
/// Parses the `t` and `v1` components, checks timestamp tolerance, and verifies
/// the HMAC-SHA256 of `"<timestamp>.<raw_body>"`.
pub fn webhook_verify_stripe(
    payload: &[u8],
    signature: &str,
    secret: &[u8],
    tolerance: u64,
) -> Result<bool, String> {
    let mut parts: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
    for item in signature.split(',') {
        let item = item.trim();
        if let Some(pos) = item.find('=') {
            let key = &item[..pos];
            let value = &item[pos + 1..];
            parts.insert(key, value);
        }
    }

    let timestamp_str = parts.get("t").ok_or("missing t component")?;
    let sig_hex = parts.get("v1").ok_or("missing v1 component")?;

    let timestamp: u64 = timestamp_str
        .parse()
        .map_err(|_| "invalid timestamp".to_string())?;

    if tolerance > 0 {
        let now = now_secs();
        let diff = if now > timestamp { now - timestamp } else { timestamp - now };
        if diff > tolerance {
            return Err("timestamp outside tolerance window".to_string());
        }
    }

    let signed_payload = format!("{}.", timestamp);
    let mut signed = signed_payload.into_bytes();
    signed.extend_from_slice(payload);

    let expected = hmac_sha256_hex(secret, &signed);
    if constant_time_eq(&expected, sig_hex) {
        Ok(true)
    } else {
        Err("signature mismatch".to_string())
    }
}

/// Convenience: dispatch to the correct webhook verifier based on provider name.
pub fn webhook_verify(
    payload: &[u8],
    signature: &str,
    secret: &[u8],
    provider: &str,
    tolerance: u64,
) -> Result<bool, String> {
    match provider {
        "stripe" => webhook_verify_stripe(payload, signature, secret, tolerance),
        "github" => Ok(webhook_verify_github(payload, signature, secret)),
        _ => Ok(webhook_verify_generic(payload, signature, secret)),
    }
}

// ---------------------------------------------------------------------------
// jsonable_encoder — convert Python-compatible types into serde_json::Value
// ---------------------------------------------------------------------------

use serde_json::Value;

/// Recursively convert a `serde_json::Value` into a JSON-serializable form,
/// applying include/exclude/exclude_none filtering.
///
/// Dates, datetimes, UUIDs, Decimals are expected as strings in the input.
/// bytes -> string (utf-8 lossy).
pub fn jsonable_encoder(
    value: &Value,
    include: Option<&std::collections::HashSet<String>>,
    exclude: Option<&std::collections::HashSet<String>>,
    exclude_none: bool,
) -> Value {
    match value {
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => value.clone(),

        Value::Array(arr) => {
            let items: Vec<Value> = arr.iter().map(|v| jsonable_encoder(v, include, exclude, exclude_none)).collect();
            Value::Array(items)
        }

        Value::Object(obj) => {
            let mut out = serde_json::Map::new();
            for (k, v) in obj {
                if let Some(inc) = include {
                    if !inc.contains(k) {
                        continue;
                    }
                }
                if let Some(exc) = exclude {
                    if exc.contains(k) {
                        continue;
                    }
                }
                if exclude_none && v.is_null() {
                    continue;
                }
                out.insert(k.clone(), jsonable_encoder(v, include, exclude, exclude_none));
            }
            Value::Object(out)
        }
    }
}



// ---------------------------------------------------------------------------
// Hex encoding helper
// ---------------------------------------------------------------------------

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hmac_sha256_roundtrip() {
        let sig = hmac_sha256(b"secret", b"data");
        assert!(hmac_sha256_verify(b"secret", b"data", &sig));
        assert!(!hmac_sha256_verify(b"wrong", b"data", &sig));
    }

    #[test]
    fn test_base64url_roundtrip() {
        let data = b"hello world!";
        let encoded = base64url_encode(data);
        let decoded = base64url_decode(&encoded).unwrap();
        assert_eq!(decoded, data);
    }

    #[test]
    fn test_md5_hex() {
        let hash = md5_hex(b"hello");
        assert_eq!(hash, "5d41402abc4b2a76b9719d911017c592");
    }

    #[test]
    fn test_jwt_encode_decode() {
        let token = jwt_encode(r#"{"sub":"user1"}"#, "secret", None).unwrap();
        let payload = jwt_decode(&token, "secret", true).unwrap();
        let v: serde_json::Value = serde_json::from_str(&payload).unwrap();
        assert_eq!(v["sub"], "user1");
    }

    #[test]
    fn test_jwt_invalid_signature() {
        let token = jwt_encode(r#"{"sub":"user1"}"#, "secret", None).unwrap();
        let result = jwt_decode(&token, "wrong-secret", true);
        assert!(result.is_err());
    }

    #[test]
    fn test_jwt_with_expiry() {
        let token = jwt_encode(r#"{"sub":"user1"}"#, "secret", Some(3600)).unwrap();
        let payload = jwt_decode(&token, "secret", true).unwrap();
        let v: serde_json::Value = serde_json::from_str(&payload).unwrap();
        assert!(v["exp"].as_u64().unwrap() > now_secs());
    }

    #[test]
    fn test_session_sign_verify() {
        let data = b"test session data";
        let signed = session_sign(data, b"secret");
        let result = session_verify(&signed, b"secret");
        assert_eq!(result.unwrap(), data);
    }

    #[test]
    fn test_session_verify_tampered() {
        let signed = session_sign(b"test", b"secret");
        assert!(session_verify(&signed, b"wrong-secret").is_none());
    }

    #[test]
    fn test_csrf_generate_token() {
        let t1 = csrf_generate_token(b"secret");
        let t2 = csrf_generate_token(b"secret");
        assert_ne!(t1, t2);
        assert_eq!(t1.len(), 64);
    }

    #[test]
    fn test_constant_time_eq() {
        assert!(constant_time_eq("abc", "abc"));
        assert!(!constant_time_eq("abc", "abd"));
        assert!(!constant_time_eq("abc", "ab"));
    }

    #[test]
    fn test_random_bytes_length() {
        assert_eq!(random_bytes(32).len(), 32);
        assert_eq!(random_bytes(0).len(), 0);
    }

    // -- webhook tests --

    #[test]
    fn test_webhook_generic() {
        let payload = b"test body";
        let secret = b"whsec_test";
        let sig = hmac_sha256_hex(secret, payload);
        assert!(webhook_verify_generic(payload, &sig, secret));
        assert!(!webhook_verify_generic(payload, "deadbeef", secret));
    }

    #[test]
    fn test_webhook_github() {
        let payload = b"payload";
        let secret = b"secret";
        let raw_sig = hmac_sha256_hex(secret, payload);
        let header = format!("sha256={}", raw_sig);
        assert!(webhook_verify_github(payload, &header, secret));
        assert!(!webhook_verify_github(payload, "sha256=bad", secret));
    }

    #[test]
    fn test_webhook_stripe_valid() {
        let payload = b"{\"id\":\"evt_123\"}";
        let secret = b"whsec_stripe";
        let ts = now_secs();
        let signed_input = format!("{}.", ts);
        let mut signed = signed_input.into_bytes();
        signed.extend_from_slice(payload);
        let expected_sig = hmac_sha256_hex(secret, &signed);
        let header = format!("t={},v1={},v0=deadbeef", ts, expected_sig);
        let result = webhook_verify_stripe(payload, &header, secret, 300);
        assert!(result.is_ok());
    }

    #[test]
    fn test_webhook_stripe_tolerance_exceeded() {
        let payload = b"body";
        let secret = b"secret";
        let old_ts = now_secs() - 1000;
        let signed_input = format!("{}.", old_ts);
        let mut signed = signed_input.into_bytes();
        signed.extend_from_slice(payload);
        let expected_sig = hmac_sha256_hex(secret, &signed);
        let header = format!("t={},v1={}", old_ts, expected_sig);
        let result = webhook_verify_stripe(payload, &header, secret, 300);
        assert!(result.is_err());
    }

    #[test]
    fn test_webhook_verify_dispatch() {
        let payload = b"data";
        let secret = b"key";
        let sig = hmac_sha256_hex(secret, payload);
        assert!(webhook_verify(payload, &sig, secret, "generic", 0).unwrap());
        assert!(webhook_verify(payload, &format!("sha256={}", sig), secret, "github", 0).unwrap());
    }

    // -- jsonable_encoder tests --

    #[test]
    fn test_jsonable_encoder_primitives() {
        assert_eq!(jsonable_encoder(&Value::Null, None, None, false), Value::Null);
        assert_eq!(jsonable_encoder(&Value::Bool(true), None, None, false), Value::Bool(true));
    }

    #[test]
    fn test_jsonable_encoder_array() {
        let arr = serde_json::json!([1, "two", null]);
        let result = jsonable_encoder(&arr, None, None, false);
        assert_eq!(result, arr);
    }

    #[test]
    fn test_jsonable_encoder_object_exclude_none() {
        let obj = serde_json::json!({"a": 1, "b": null, "c": "hello"});
        let result = jsonable_encoder(&obj, None, None, true);
        assert!(result.as_object().unwrap().get("b").is_none());
        assert_eq!(result["a"], 1);
    }

    #[test]
    fn test_jsonable_encoder_include() {
        let obj = serde_json::json!({"a": 1, "b": 2, "c": 3});
        let include: std::collections::HashSet<String> = ["a".into(), "c".into()].into();
        let result = jsonable_encoder(&obj, Some(&include), None, false);
        let keys: Vec<&str> = result.as_object().unwrap().keys().map(|s| s.as_str()).collect();
        let mut sorted = keys.clone();
        sorted.sort();
        assert_eq!(sorted, vec!["a", "c"]);
    }

    #[test]
    fn test_jsonable_encoder_exclude() {
        let obj = serde_json::json!({"a": 1, "b": 2});
        let exclude: std::collections::HashSet<String> = ["b".into()].into();
        let result = jsonable_encoder(&obj, None, Some(&exclude), false);
        assert!(result.as_object().unwrap().get("b").is_none());
        assert_eq!(result["a"], 1);
    }
}
