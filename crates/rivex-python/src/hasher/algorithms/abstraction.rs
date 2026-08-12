//! Hashing algorithm abstraction trait and engine.

use super::argon2::Argon2Algorithm;
use super::bcrypt::BcryptAlgorithm;

/// Trait defining the contract for password hashing algorithm implementations.
pub trait HashingAlgorithmTrait: Send + Sync {
    /// Name of the algorithm (e.g. "argon2", "bcrypt").
    fn name(&self) -> &'static str;

    /// Hash a plaintext password.
    fn hash_password(&self, password: &str) -> Result<String, String>;

    /// Verify a plaintext password against a hash string.
    fn verify_password(&self, password: &str, hash: &str) -> Result<bool, String>;

    /// Check whether this algorithm implementation supports the given hash string format.
    fn supports_hash(&self, hash: &str) -> bool;
}

/// Factory function to load default registered hashing algorithm providers.
pub fn default_algorithms() -> Vec<Box<dyn HashingAlgorithmTrait>> {
    vec![
        Box::new(Argon2Algorithm::new()),
        Box::new(BcryptAlgorithm::default()),
    ]
}
