//! Raw AES-256-GCM encryption and decryption.

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};

use super::abstraction::DataProtectionMiddlewareTrait;
use super::key::KeyManager;
use crate::abstraction::MiddlewareTrait;

/// Protects and unprotects raw byte payloads with AES-256-GCM,
/// trying the primary key and all retired keys on decryption.
#[derive(Debug, Clone)]
pub struct RawDataProtectorMiddleware {
    keys: KeyManager,
}

impl RawDataProtectorMiddleware {
    pub fn new(keys: KeyManager) -> Self {
        Self { keys }
    }

    pub fn protect(&self, data: &[u8]) -> Result<Vec<u8>, String> {
        let mut nonce_bytes = [0u8; 12];
        getrandom::getrandom(&mut nonce_bytes).map_err(|e| e.to_string())?;

        let key = self.keys.keys()[0];
        let cipher = Aes256Gcm::new_from_slice(&key).map_err(|e| e.to_string())?;
        let nonce = Nonce::from_slice(&nonce_bytes);

        let mut cipher_text = cipher.encrypt(nonce, data).map_err(|e| e.to_string())?;
        let mut result = Vec::with_capacity(12 + cipher_text.len());
        result.extend_from_slice(&nonce_bytes);
        result.append(&mut cipher_text);
        Ok(result)
    }

    pub fn unprotect(&self, data: &[u8]) -> Result<Vec<u8>, String> {
        if data.len() < 28 {
            return Err("Decryption failed: payload too short".to_string());
        }

        let nonce_bytes = &data[..12];
        let payload = &data[12..];
        let nonce = Nonce::from_slice(nonce_bytes);

        for k in self.keys.keys() {
            if let Ok(cipher) = Aes256Gcm::new_from_slice(&k) {
                if let Ok(plaintext) = cipher.decrypt(nonce, payload) {
                    return Ok(plaintext);
                }
            }
        }

        Err("Decryption failed: invalid key or tampered cipher_text".to_string())
    }
}

impl MiddlewareTrait for RawDataProtectorMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "data_protection_raw"
    }
}

impl DataProtectionMiddlewareTrait for RawDataProtectorMiddleware {
    fn protection_kind(&self) -> &'static str {
        "raw"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roundtrip_raw() {
        let keys = KeyManager::new(&[0x55u8; 32]).unwrap();
        let protector = RawDataProtectorMiddleware::new(keys);

        let encrypted = protector.protect(b"secret bytes").unwrap();
        let decrypted = protector.unprotect(&encrypted).unwrap();
        assert_eq!(decrypted, b"secret bytes");
    }

    #[test]
    fn test_unprotect_with_retired_key() {
        let keys = KeyManager::new(&[0x55u8; 32]).unwrap();
        let protector = RawDataProtectorMiddleware::new(keys.clone());
        let encrypted = protector.protect(b"old payload").unwrap();

        keys.rotate_key(&[0xAAu8; 32]).unwrap();
        let decrypted = protector.unprotect(&encrypted).unwrap();
        assert_eq!(decrypted, b"old payload");
    }

    #[test]
    fn test_tampered_payload_fails() {
        let keys = KeyManager::new(&[0x55u8; 32]).unwrap();
        let protector = RawDataProtectorMiddleware::new(keys);

        let mut encrypted = protector.protect(b"secret bytes").unwrap();
        let last = encrypted.len() - 1;
        encrypted[last] ^= 0xFF;
        assert!(protector.unprotect(&encrypted).is_err());
    }
}
