//! Argon2 hashing algorithm implementation.

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2 as ExternalArgon2;

use super::abstraction::HashingAlgorithmTrait;

pub struct Argon2Algorithm;

impl Argon2Algorithm {
    pub fn new() -> Self {
        Self
    }
}

impl Default for Argon2Algorithm {
    fn default() -> Self {
        Self::new()
    }
}

impl HashingAlgorithmTrait for Argon2Algorithm {
    fn name(&self) -> &'static str {
        crate::constants::HashAlgorithm::ARGON2
    }

    fn hash_password(&self, password: &str) -> Result<String, String> {
        let mut salt_bytes = [0u8; 16];
        getrandom::getrandom(&mut salt_bytes)
            .map_err(|e| format!("rng error: {}", e))?;
        let salt = SaltString::encode_b64(&salt_bytes)
            .map_err(|e| format!("salt encoding error: {}", e))?;
        let argon2 = ExternalArgon2::default();
        argon2
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| format!("argon2 hash error: {}", e))
    }

    fn verify_password(&self, password: &str, hash: &str) -> Result<bool, String> {
        let parsed = PasswordHash::new(hash).map_err(|e| format!("invalid argon2 hash: {}", e))?;
        Ok(ExternalArgon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok())
    }

    fn supports_hash(&self, hash: &str) -> bool {
        hash.starts_with("$argon2")
    }
}
