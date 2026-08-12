//! Data protection module.

pub mod abstraction;
pub mod backends;
pub mod protector;

pub use protector::DataProtector;
