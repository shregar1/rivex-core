//! GIL-friendly concurrent cache module.

pub mod abstraction;
pub mod backends;
pub mod dashmap_cache;

pub use dashmap_cache::Cache;
