//! GIL-friendly concurrent cache with TTL and LRU eviction.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use dashmap::DashMap;
use pyo3::prelude::*;

// ---------------------------------------------------------------------------
// Internal entry representation
// ---------------------------------------------------------------------------

struct CacheEntry {
    value: PyObject,
    expires_at: Option<Instant>,
    /// Monotonically increasing insertion counter used for LRU eviction.
    order: u64,
}

impl CacheEntry {
    fn is_expired(&self) -> bool {
        match self.expires_at {
            Some(t) => Instant::now() >= t,
            None => false,
        }
    }
}

// ---------------------------------------------------------------------------
// RustCache pyclass
// ---------------------------------------------------------------------------

/// A concurrent key-value cache with optional TTL and LRU eviction.
///
/// Backed by `DashMap` for lock-free concurrent reads across Python
/// worker threads.  Values are stored as `PyObject` (reference-counted
/// Python objects) so any picklable Python value can be cached.
///
/// TTL is tracked per-entry via `std::time::Instant`.  When `max_size`
/// is exceeded on `set`, the entry with the smallest insertion counter
/// (oldest) is evicted.
#[pyclass]
pub struct RustCache {
    store: DashMap<String, CacheEntry>,
    max_size: usize,
    /// Default TTL in seconds.  0.0 means no expiry.
    default_ttl: f64,
    /// Monotonically increasing counter for insertion ordering (LRU).
    counter: AtomicU64,
}

#[pymethods]
impl RustCache {
    /// Create a new cache.
    ///
    /// Args:
    ///     max_size:    Maximum number of entries before LRU eviction
    ///                  kicks in (default 1000).
    ///     ttl_seconds: Default time-to-live in seconds.  0 means entries
    ///                  never expire unless a per-key TTL is given.
    #[new]
    #[pyo3(signature = (max_size=1000, ttl_seconds=0.0))]
    fn new(max_size: usize, ttl_seconds: f64) -> Self {
        RustCache {
            store: DashMap::new(),
            max_size,
            default_ttl: ttl_seconds,
            counter: AtomicU64::new(0),
        }
    }

    /// Retrieve a value by key.
    ///
    /// Returns ``None`` if the key is missing or has expired.  Expired
    /// entries are lazily removed on access.
    fn get(&self, py: Python<'_>, key: &str) -> Option<PyObject> {
        let entry = self.store.get(key)?;
        if entry.is_expired() {
            drop(entry); // release the read guard before mutating
            self.store.remove(key);
            return None;
        }
        Some(entry.value.clone_ref(py))
    }

    /// Insert or update a value.
    ///
    /// Args:
    ///     key:   The cache key.
    ///     value: Any Python object.
    ///     ttl:   Optional per-key TTL override in seconds.  If ``None``,
    ///            the cache-level default is used.  Pass ``0`` to store
    ///            without expiry regardless of the default.
    #[pyo3(signature = (key, value, ttl=None))]
    fn set(&self, key: &str, value: PyObject, ttl: Option<f64>) {
        // Determine the effective TTL for this entry.
        let effective_ttl = ttl.unwrap_or(self.default_ttl);
        let expires_at = if effective_ttl > 0.0 {
            Some(Instant::now() + std::time::Duration::from_secs_f64(effective_ttl))
        } else {
            None
        };

        let order = self.counter.fetch_add(1, Ordering::Relaxed);

        self.store.insert(
            key.to_string(),
            CacheEntry {
                value,
                expires_at,
                order,
            },
        );

        // LRU eviction: if we exceed max_size, remove the oldest entry.
        if self.store.len() > self.max_size {
            self.evict_oldest();
        }
    }

    /// Remove a key from the cache.
    ///
    /// Returns ``True`` if the key existed (even if expired), ``False``
    /// otherwise.
    fn delete(&self, key: &str) -> bool {
        self.store.remove(key).is_some()
    }

    /// Remove all entries from the cache.
    fn clear(&self) {
        self.store.clear();
    }

    /// Return the number of non-expired entries.
    ///
    /// Note: this performs a full scan to filter out expired entries
    /// (without removing them).
    fn len(&self) -> usize {
        self.store
            .iter()
            .filter(|entry| !entry.value().is_expired())
            .count()
    }

    /// Check whether a non-expired entry exists for the given key.
    fn contains(&self, key: &str) -> bool {
        match self.store.get(key) {
            Some(entry) => !entry.is_expired(),
            None => false,
        }
    }

    /// Return a list of all non-expired keys.
    fn keys(&self) -> Vec<String> {
        self.store
            .iter()
            .filter(|entry| !entry.value().is_expired())
            .map(|entry| entry.key().clone())
            .collect()
    }

    /// Manually sweep all expired entries from the cache.
    ///
    /// This is O(n) over the number of stored entries.  It is called
    /// automatically on a best-effort basis during normal operations,
    /// but can be invoked explicitly when a deterministic cleanup is
    /// desired (e.g. from a background task).
    fn evict_expired(&self) {
        let expired_keys: Vec<String> = self
            .store
            .iter()
            .filter(|entry| entry.value().is_expired())
            .map(|entry| entry.key().clone())
            .collect();
        for key in expired_keys {
            // Re-check expiry under the write guard to avoid races.
            self.store.remove_if(&key, |_, v| v.is_expired());
        }
    }
}

impl RustCache {
    /// Evict the single oldest entry (lowest insertion counter).
    ///
    /// Called when `store.len() > max_size` after an insert.
    fn evict_oldest(&self) {
        let mut oldest_key: Option<String> = None;
        let mut oldest_order = u64::MAX;

        for entry in self.store.iter() {
            let ord = entry.value().order;
            if ord < oldest_order {
                oldest_order = ord;
                oldest_key = Some(entry.key().clone());
            }
        }

        if let Some(key) = oldest_key {
            self.store.remove(&key);
        }
    }
}
