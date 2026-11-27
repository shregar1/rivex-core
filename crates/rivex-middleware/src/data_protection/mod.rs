//! Data protection: key management, raw encryption, and JSON payloads.

pub mod abstraction;
pub mod json;
pub mod key;
pub mod raw;

pub use abstraction::DataProtectionMiddlewareTrait;
pub use json::JSONDataProtectorMiddleware;
pub use key::KeyManager;
pub use raw::RawDataProtectorMiddleware;

use crate::abstraction::MiddlewareTrait;
use serde_json::Value;

/// Composite facade composing [`KeyManager`] and [`JSONDataProtectorMiddleware`]
/// behind the original `DataProtector` API.
#[derive(Debug, Clone)]
pub struct DataProtector {
    key_manager: KeyManager,
    json: JSONDataProtectorMiddleware,
}

impl DataProtector {
    pub fn new(key: &[u8]) -> Result<Self, String> {
        let key_manager = KeyManager::new(key)?;
        let json = JSONDataProtectorMiddleware::new(RawDataProtectorMiddleware::new(key_manager.clone()));
        Ok(Self { key_manager, json })
    }

    pub fn rotate_key(&self, new_key: &[u8]) -> Result<(), String> {
        self.key_manager.rotate_key(new_key)
    }

    pub fn protect_raw(&self, data: &[u8]) -> Result<Vec<u8>, String> {
        RawDataProtectorMiddleware::new(self.key_manager.clone()).protect(data)
    }

    pub fn unprotect_raw(&self, data: &[u8]) -> Result<Vec<u8>, String> {
        RawDataProtectorMiddleware::new(self.key_manager.clone()).unprotect(data)
    }

    pub fn protect_json(&self, data: Value, purpose: Option<&str>) -> Result<Vec<u8>, String> {
        self.json.protect(data, purpose)
    }

    pub fn unprotect_json(&self, data: &[u8], purpose: Option<&str>) -> Result<Value, String> {
        self.json.unprotect(data, purpose)
    }
}

impl MiddlewareTrait for DataProtector {
    fn middleware_kind(&self) -> &'static str {
        "data_protection_facade"
    }
}

impl DataProtectionMiddlewareTrait for DataProtector {
    fn protection_kind(&self) -> &'static str {
        "facade"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_data_protector() {
        let key = [0x55u8; 32];
        let protector = DataProtector::new(&key).unwrap();

        let payload = json!({"user_id": 42});
        let encrypted = protector
            .protect_json(payload.clone(), Some("session"))
            .unwrap();
        let decrypted = protector.unprotect_json(&encrypted, Some("session")).unwrap();
        assert_eq!(decrypted, payload);

        let err = protector.unprotect_json(&encrypted, Some("csrf"));
        assert!(err.is_err());
        assert!(err.unwrap_err().contains("Purpose mismatch"));
    }

    #[test]
    fn test_kinds() {
        let protector = DataProtector::new(&[0x55u8; 32]).unwrap();
        assert_eq!(protector.protection_kind(), "facade");
        assert_eq!(protector.key_manager.protection_kind(), "key");
        assert_eq!(protector.json.protection_kind(), "json");
    }
}