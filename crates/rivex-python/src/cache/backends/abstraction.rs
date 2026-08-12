//! Cache backend trait interface definition.

use pyo3::prelude::*;

/// Trait defining the contract for cache backends.
pub trait CacheBackendTrait: Send + Sync {
    /// Retrieve a value by key.
    fn get(&self, py: Python<'_>, key: &str) -> Option<PyObject>;

    /// Insert or update a value with an optional TTL override in seconds.
    fn set(&self, key: &str, value: PyObject, ttl: Option<f64>);

    /// Remove a key from the cache. Returns true if the key existed.
    fn delete(&self, key: &str) -> bool;

    /// Clear all entries from the cache.
    fn clear(&self);

    /// Return the number of active non-expired entries.
    fn len(&self) -> usize;

    /// Check if a non-expired entry exists for the given key.
    fn contains(&self, key: &str) -> bool;

    /// Return all active non-expired keys.
    fn keys(&self) -> Vec<String>;

    /// Evict expired entries from the cache.
    fn evict_expired(&self);
}
