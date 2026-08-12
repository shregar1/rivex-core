//! Rust-native password hashing -- bcrypt and Argon2id.
//!
//! Exposes PyO3 classes to Python:
//!
//! - `Argon2` -- Argon2id hasher class (`hash`, `verify`)
//! - `Bcrypt` -- Bcrypt hasher class (`hash`, `verify`)
//! - `PasswordHasherEngine` -- Unified password hasher engine class (`hash`, `verify`)

pub mod abstraction;
pub mod algorithms;
pub mod argon2;
pub mod bcrypt;

pub use abstraction::PasswordHasherEngine;
pub use argon2::Argon2;
pub use bcrypt::Bcrypt;
