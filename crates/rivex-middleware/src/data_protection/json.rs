//! JSON payload protection with optional purpose binding.

use serde_json::Value;

use super::abstraction::DataProtectionMiddlewareTrait;
use super::raw::RawDataProtectorMiddleware;
use crate::abstraction::MiddlewareTrait;

/// Protects and unprotects structured JSON payloads, optionally bound
/// to a purpose string that must match on unprotection.
#[derive(Debug, Clone)]
pub struct JSONDataProtectorMiddleware {
    raw: RawDataProtectorMiddleware,
}

impl JSONDataProtectorMiddleware {
    pub fn new(raw: RawDataProtectorMiddleware) -> Self {
        Self { raw }
    }

    pub fn protect(&self, data: Value, purpose: Option<&str>) -> Result<Vec<u8>, String> {
        let mut obj = serde_json::Map::new();
        obj.insert("d".to_string(), data);
        if let Some(p) = purpose {
            obj.insert("p".to_string(), Value::String(p.to_string()));
        }
        let json_bytes = serde_json::to_vec(&Value::Object(obj)).map_err(|e| e.to_string())?;
        self.raw.protect(&json_bytes)
    }

    pub fn unprotect(&self, data: &[u8], purpose: Option<&str>) -> Result<Value, String> {
        let plaintext = self.raw.unprotect(data)?;
        let val: Value = serde_json::from_slice(&plaintext).map_err(|e| e.to_string())?;

        if let Some(p) = purpose {
            let found_p = val.get("p").and_then(|v| v.as_str());
            if found_p != Some(p) {
                return Err(format!(
                    "Purpose mismatch: expected {:?}, got {:?}",
                    p, found_p
                ));
            }
        }

        val.get("d")
            .cloned()
            .ok_or_else(|| "Invalid payload structure".to_string())
    }
}

impl MiddlewareTrait for JSONDataProtectorMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "data_protection_json"
    }
}

impl DataProtectionMiddlewareTrait for JSONDataProtectorMiddleware {
    fn protection_kind(&self) -> &'static str {
        "json"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_json_roundtrip() {
        let keys = super::super::key::KeyManager::new(&[0x55u8; 32]).unwrap();
        let protector = JSONDataProtectorMiddleware::new(RawDataProtectorMiddleware::new(keys));

        let payload = json!({"user_id": 42});
        let encrypted = protector.protect(payload.clone(), Some("session")).unwrap();
        let decrypted = protector.unprotect(&encrypted, Some("session")).unwrap();
        assert_eq!(decrypted, payload);
    }

    #[test]
    fn test_purpose_mismatch_fails() {
        let keys = super::super::key::KeyManager::new(&[0x55u8; 32]).unwrap();
        let protector = JSONDataProtectorMiddleware::new(RawDataProtectorMiddleware::new(keys));

        let encrypted = protector.protect(json!({"user_id": 42}), Some("session")).unwrap();
        let err = protector.unprotect(&encrypted, Some("csrf")).unwrap_err();
        assert!(err.contains("Purpose mismatch"));
    }
}
