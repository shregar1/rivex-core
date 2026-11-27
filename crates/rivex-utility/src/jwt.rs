//! JWT (HS256) utility.

use serde_json::Value;

use crate::abstraction::UtilityTrait;
use crate::base64::Base64Util;
use crate::crypto::CryptoUtil;

/// JWT error type.
#[derive(Debug)]
pub enum JWTError {
    InvalidToken(String),
    ExpiredToken,
    UnsupportedAlgorithm(String),
}

impl std::fmt::Display for JWTError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JWTError::InvalidToken(msg) => write!(f, "{msg}"),
            JWTError::ExpiredToken => f.write_str("Token has expired"),
            JWTError::UnsupportedAlgorithm(alg) => write!(f, "Unsupported algorithm: {alg}"),
        }
    }
}

impl std::error::Error for JWTError {}

/// JWT (HS256) facade.
pub struct JwtUtil;

impl JwtUtil {
    /// Encode a JSON payload string into a signed JWT (HS256).
    /// `expires_in` adds an `exp` claim (seconds from now).
    pub fn encode(
        payload_json: &str,
        secret: &str,
        expires_in: Option<u64>,
    ) -> Result<String, JWTError> {
        let header = r#"{"alg":"HS256","typ":"JWT"}"#;
        let payload = if let Some(exp_secs) = expires_in {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let exp = now + exp_secs;
            let mut p: Value = serde_json::from_str(payload_json)
                .map_err(|e| JWTError::InvalidToken(e.to_string()))?;
            p.as_object_mut()
                .ok_or_else(|| JWTError::InvalidToken("payload must be object".into()))?
                .insert("exp".into(), Value::from(exp));
            serde_json::to_string(&p).unwrap()
        } else {
            payload_json.to_string()
        };

        let h = Base64Util::url_encode(header.as_bytes());
        let p = Base64Util::url_encode(payload.as_bytes());
        let signing_input = format!("{h}.{p}");
        let sig = CryptoUtil::hmac_sha256(secret.as_bytes(), signing_input.as_bytes());
        let s = Base64Util::url_encode(&sig);
        Ok(format!("{signing_input}.{s}"))
    }

    /// Decode (and optionally verify) a JWT. When `verify` is
    /// `true` the signature is checked and the `exp` claim
    /// (if present) is enforced.
    pub fn decode(token: &str, secret: &str, verify: bool) -> Result<String, JWTError> {
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return Err(JWTError::InvalidToken(
                "Token must have exactly three segments".into(),
            ));
        }
        let (header_seg, payload_seg, sig_seg) = (parts[0], parts[1], parts[2]);

        if verify {
            let signing_input = format!("{header_seg}.{payload_seg}");
            let actual = Base64Util::url_decode(sig_seg)
                .map_err(|e| JWTError::InvalidToken(format!("Invalid signature encoding: {e}")))?;
            if !CryptoUtil::hmac_sha256_verify(secret.as_bytes(), signing_input.as_bytes(), &actual) {
                return Err(JWTError::InvalidToken(
                    "Signature verification failed".into(),
                ));
            }
        }

        let payload_bytes = Base64Util::url_decode(payload_seg)
            .map_err(|e| JWTError::InvalidToken(format!("Invalid payload: {e}")))?;
        let payload_str = String::from_utf8(payload_bytes)
            .map_err(|e| JWTError::InvalidToken(format!("Invalid payload UTF-8: {e}")))?;

        if verify {
            if let Ok(val) = serde_json::from_str::<Value>(&payload_str) {
                if let Some(exp) = val.get("exp").and_then(|v| v.as_u64()) {
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0);
                    if exp < now {
                        return Err(JWTError::ExpiredToken);
                    }
                }
            }
        }

        Ok(payload_str)
    }
}

impl UtilityTrait for JwtUtil {
    fn utility_kind(&self) -> &'static str {
        "jwt"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encode_decode_round_trip() {
        let token = JwtUtil::encode(r#"{"sub":"user1"}"#, "secret", None).unwrap();
        let payload = JwtUtil::decode(&token, "secret", true).unwrap();
        let v: Value = serde_json::from_str(&payload).unwrap();
        assert_eq!(v["sub"], "user1");
    }
    #[test]
    fn invalid_signature() {
        let token = JwtUtil::encode(r#"{"sub":"user1"}"#, "secret", None).unwrap();
        assert!(JwtUtil::decode(&token, "wrong-secret", true).is_err());
    }
    #[test]
    fn with_expiry() {
        let token = JwtUtil::encode(r#"{"sub":"user1"}"#, "secret", Some(3600)).unwrap();
        let payload = JwtUtil::decode(&token, "secret", true).unwrap();
        let v: Value = serde_json::from_str(&payload).unwrap();
        assert!(v["exp"].as_u64().unwrap() > 0);
    }
    #[test]
    fn utility_kind() {
        assert_eq!(JwtUtil.utility_kind(), "jwt");
    }
}
