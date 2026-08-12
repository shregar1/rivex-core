//! Concurrent DashMap-backed in-memory cache backend with TTL & LRU eviction.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use dashmap::DashMap;
use pyo3::prelude::*;

use super::abstraction::CacheBackendTrait;

struct CacheEntry {
    value: PyObject,
    expires_at: Option<Instant>,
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

pub struct DashMapCacheBackend {
    store: DashMap<String, CacheEntry>,
    max_size: usize,
    default_ttl: f64,
    counter: AtomicU64,
}

impl DashMapCacheBackend {
    pub fn new(max_size: usize, ttl_seconds: f64) -> Self {
        DashMapCacheBackend {
            store: DashMap::new(),
            max_size,
            default_ttl: ttl_seconds,
            counter: AtomicU64::new(0),
        }
    }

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

impl CacheBackendTrait for DashMapCacheBackend {
    fn get(&self, py: Python<'_>, key: &str) -> Option<PyObject> {
        let entry = self.store.get(key)?;
        if entry.is_expired() {
            drop(entry);
            self.store.remove(key);
            return None;
        }
        Some(entry.value.clone_ref(py))
    }

    fn set(&self, key: &str, value: PyObject, ttl: Option<f64>) {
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

        if self.store.len() > self.max_size {
            self.evict_oldest();
        }
    }

    fn delete(&self, key: &str) -> bool {
        self.store.remove(key).is_some()
    }

    fn clear(&self) {
        self.store.clear();
    }

    fn len(&self) -> usize {
        self.store
            .iter()
            .filter(|entry| !entry.value().is_expired())
            .count()
    }

    fn contains(&self, key: &str) -> bool {
        match self.store.get(key) {
            Some(entry) => !entry.is_expired(),
            None => false,
        }
    }

    fn keys(&self) -> Vec<String> {
        self.store
            .iter()
            .filter(|entry| !entry.value().is_expired())
            .map(|entry| entry.key().clone())
            .collect()
    }

    fn evict_expired(&self) {
        let expired_keys: Vec<String> = self
            .store
            .iter()
            .filter(|entry| entry.value().is_expired())
            .map(|entry| entry.key().clone())
            .collect();
        for key in expired_keys {
            self.store.remove_if(&key, |_, v| v.is_expired());
        }
    }
}
