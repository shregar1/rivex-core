use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use serde_json::Value;
use std::sync::Arc;
use parking_lot::RwLock;

#[derive(Debug, Clone)]
pub struct DataProtector {
    primary_key: Arc<RwLock<[u8; 32]>>,
    old_keys: Arc<RwLock<Vec<[u8; 32]>>>,
}

impl DataProtector {
    pub fn new(key: &[u8]) -> Result<Self, String> {
        if key.len() != 32 {
            return Err("Key must be exactly 32 bytes (256 bits)".to_string());
        }
        let mut primary = [0u8; 32];
        primary.copy_from_slice(key);

        Ok(Self {
            primary_key: Arc::new(RwLock::new(primary)),
            old_keys: Arc::new(RwLock::new(Vec::new())),
        })
    }

    pub fn rotate_key(&self, new_key: &[u8]) -> Result<(), String> {
        if new_key.len() != 32 {
            return Err("Key must be exactly 32 bytes (256 bits)".to_string());
        }
        let mut next = [0u8; 32];
        next.copy_from_slice(new_key);

        let old = *self.primary_key.read();
        self.old_keys.write().push(old);
        *self.primary_key.write() = next;
        Ok(())
    }

    pub fn protect_raw(&self, plaintext: &[u8]) -> Result<Vec<u8>, String> {
        let mut nonce_bytes = [0u8; 12];
        getrandom::getrandom(&mut nonce_bytes).map_err(|e| e.to_string())?;

        let key = *self.primary_key.read();
        let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
        let nonce = Nonce::from_slice(&nonce_bytes);

        let mut ciphertext = cipher.encrypt(nonce, plaintext).map_err(|e| e.to_string())?;
        let mut result = Vec::with_capacity(12 + ciphertext.len());
        result.extend_from_slice(&nonce_bytes);
        result.append(&mut ciphertext);
        Ok(result)
    }

    pub fn unprotect_raw(&self, ciphertext: &[u8]) -> Result<Vec<u8>, String> {
        if ciphertext.len() < 28 {
            return Err("Decryption failed: payload too short".to_string());
        }

        let nonce_bytes = &ciphertext[..12];
        let payload = &ciphertext[12..];
        let nonce = Nonce::from_slice(nonce_bytes);

        let keys = {
            let primary = *self.primary_key.read();
            let olds = self.old_keys.read().clone();
            let mut list = vec![primary];
            list.extend(olds.into_iter().rev());
            list
        };

        for k in keys {
            if let Ok(cipher) = Aes256Gcm::new_from_slice(&k) {
                if let Ok(plaintext) = cipher.decrypt(nonce, payload) {
                    return Ok(plaintext);
                }
            }
        }

        Err("Decryption failed: invalid key or tampered ciphertext".to_string())
    }

    pub fn protect_json(&self, data: Value, purpose: Option<&str>) -> Result<Vec<u8>, String> {
        let mut obj = serde_json::Map::new();
        obj.insert("d".to_string(), data);
        if let Some(p) = purpose {
            obj.insert("p".to_string(), Value::String(p.to_string()));
        }
        let json_bytes = serde_json::to_vec(&Value::Object(obj)).map_err(|e| e.to_string())?;
        self.protect_raw(&json_bytes)
    }

    pub fn unprotect_json(&self, ciphertext: &[u8], purpose: Option<&str>) -> Result<Value, String> {
        let plaintext = self.unprotect_raw(ciphertext)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_data_protector() {
        let key = [0x55u8; 32];
        let protector = DataProtector::new(&key).unwrap();

        let payload = json!({"user_id": 42});
        let encrypted = protector.protect_json(payload.clone(), Some("session")).unwrap();
        let decrypted = protector.unprotect_json(&encrypted, Some("session")).unwrap();
        assert_eq!(decrypted, payload);

        let err = protector.unprotect_json(&encrypted, Some("csrf"));
        assert!(err.is_err());
        assert!(err.unwrap_err().contains("Purpose mismatch"));
    }
}
