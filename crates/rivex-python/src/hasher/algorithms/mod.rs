//! Hashing algorithms module.

pub mod abstraction;
pub mod argon2;
pub mod bcrypt;

pub use abstraction::{default_algorithms, HashingAlgorithmTrait};
