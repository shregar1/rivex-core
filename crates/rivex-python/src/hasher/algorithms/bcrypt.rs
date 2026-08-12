//! bcrypt hashing algorithm implementation.

use super::abstraction::HashingAlgorithmTrait;

pub struct BcryptAlgorithm {
    rounds: u32,
}

impl BcryptAlgorithm {
    pub fn new(rounds: u32) -> Self {
        Self { rounds }
    }
}

impl Default for BcryptAlgorithm {
    fn default() -> Self {
        Self::new(12)
    }
}

impl HashingAlgorithmTrait for BcryptAlgorithm {
    fn name(&self) -> &'static str {
        crate::constants::HashAlgorithm::BCRYPT
    }

    fn hash_password(&self, password: &str) -> Result<String, String> {
        bcrypt::hash(password, self.rounds).map_err(|e| format!("bcrypt hash error: {}", e))
    }

    fn verify_password(&self, password: &str, hash: &str) -> Result<bool, String> {
        bcrypt::verify(password, hash).map_err(|e| format!("bcrypt verify error: {}", e))
    }

    fn supports_hash(&self, hash: &str) -> bool {
        hash.starts_with("$2b$") || hash.starts_with("$2a$") || hash.starts_with("$2y$")
    }
}
