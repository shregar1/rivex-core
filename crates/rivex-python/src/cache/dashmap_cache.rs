//! Cache PyO3 class wrapper.

use pyo3::prelude::*;

use super::backends::abstraction::CacheBackendTrait;
use super::backends::dashmap_cache::DashMapCacheBackend;

/// A concurrent key-value cache with optional TTL and LRU eviction.
#[pyclass(name = "Cache")]
pub struct Cache {
    backend: Box<dyn CacheBackendTrait>,
}

#[pymethods]
impl Cache {
    /// Create a new cache.
    #[new]
    #[pyo3(signature = (max_size=1000, ttl_seconds=0.0))]
    fn new(max_size: usize, ttl_seconds: f64) -> Self {
        Cache {
            backend: Box::new(DashMapCacheBackend::new(max_size, ttl_seconds)),
        }
    }

    /// Retrieve a value by key.
    fn get(&self, py: Python<'_>, key: &str) -> Option<PyObject> {
        self.backend.get(py, key)
    }

    /// Insert or update a value.
    #[pyo3(signature = (key, value, ttl=None))]
    fn set(&self, key: &str, value: PyObject, ttl: Option<f64>) {
        self.backend.set(key, value, ttl);
    }

    /// Remove a key from the cache.
    fn delete(&self, key: &str) -> bool {
        self.backend.delete(key)
    }

    /// Remove all entries from the cache.
    fn clear(&self) {
        self.backend.clear();
    }

    /// Return the number of non-expired entries.
    fn len(&self) -> usize {
        self.backend.len()
    }

    /// Check whether a non-expired entry exists for the given key.
    fn contains(&self, key: &str) -> bool {
        self.backend.contains(key)
    }

    /// Return a list of all non-expired keys.
    fn keys(&self) -> Vec<String> {
        self.backend.keys()
    }

    /// Manually sweep all expired entries from the cache.
    fn evict_expired(&self) {
        self.backend.evict_expired();
    }
}
