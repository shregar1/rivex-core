//! AES-256-GCM key management for data protection.

use std::sync::Arc;

use parking_lot::RwLock;

use super::abstraction::DataProtectionMiddlewareTrait;
use crate::abstraction::MiddlewareTrait;

/// Manages the primary encryption key and retired keys used for
/// decryption of previously-protected payloads.
#[derive(Debug, Clone)]
pub struct KeyManager {
    primary_key: Arc<RwLock<[u8; 32]>>,
    old_keys: Arc<RwLock<Vec<[u8; 32]>>>,
}

impl KeyManager {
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

    /// Returns the primary key followed by all retired keys, newest
    /// retired key first.
    pub fn keys(&self) -> Vec<[u8; 32]> {
        let primary = *self.primary_key.read();
        let olds = self.old_keys.read().clone();
        let mut list = vec![primary];
        list.extend(olds.into_iter().rev());
        list
    }
}

impl MiddlewareTrait for KeyManager {
    fn middleware_kind(&self) -> &'static str {
        "data_protection_key"
    }
}

impl DataProtectionMiddlewareTrait for KeyManager {
    fn protection_kind(&self) -> &'static str {
        "key"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_rejects_short_key() {
        let err = KeyManager::new(&[0u8; 16]).unwrap_err();
        assert!(err.contains("32 bytes"));
    }

    #[test]
    fn test_rotate_moves_primary_to_old() {
        let manager = KeyManager::new(&[0x55u8; 32]).unwrap();
        manager.rotate_key(&[0xAAu8; 32]).unwrap();
        manager.rotate_key(&[0xBBu8; 32]).unwrap();

        let keys = manager.keys();
        assert_eq!(keys.len(), 3);
        assert_eq!(keys[0], [0xBBu8; 32]);
        assert_eq!(keys[1], [0xAAu8; 32]);
        assert_eq!(keys[2], [0x55u8; 32]);
    }
}
