//! Rust-backed case-insensitive headers map.
//!
//! Replaces the Python ``Headers`` class from ``rivex/datastructures.py``
//! with an O(1) (amortised) lookup backed by ``indexmap::IndexMap``.
//! The Python version does an O(n) linear scan for every header lookup;
//! this version stores headers in a case-insensitive hash map and
//! preserves insertion order for iteration.

use pyo3::prelude::*;

use std::collections::hash_map::RandomState;

/// A case-insensitive, insertion-order-preserving headers map.
///
/// Wraps an ``indexmap::IndexMap`` with lowercased keys so that
/// ``get("Content-Type")`` and ``get("content-type")`` return the same
/// value.  Iteration order matches insertion order (the order headers
/// were received or added).
///
/// Python equivalent: ``rivex.datastructures.Headers``.
#[pyclass(name = "RustHeadersMap")]
#[derive(Clone)]
pub struct RustHeadersMap {
    inner: indexmap::IndexMap<String, Vec<String>, RandomState>,
}

#[pymethods]
impl RustHeadersMap {
    /// Create a new headers map, optionally from a list of ``(name, value)``
    /// tuples (the same format used in Rivex response/request dicts).
    #[new]
    #[pyo3(signature = (raw=None))]
    fn new(raw: Option<Vec<(String, String)>>) -> Self {
        let mut inner: indexmap::IndexMap<String, Vec<String>, RandomState> =
            indexmap::IndexMap::new();
        if let Some(items) = raw {
            for (k, v) in items {
                let key = k.to_lowercase();
                inner.entry(key).or_default().push(v);
            }
        }
        Self { inner }
    }

    /// Get the first value for a header name.
    ///
    /// Matching is case-insensitive. Returns ``None`` when the header
    /// is not present (does not raise).
    fn get(&self, key: &str) -> Option<&str> {
        self.inner
            .get(&key.to_lowercase())
            .and_then(|v| v.first())
            .map(|s| s.as_str())
    }

    /// Get all values for a header name (same name may appear multiple
    /// times in HTTP — e.g. ``Set-Cookie``).
    fn getlist(&self, key: &str) -> Vec<&str> {
        self.inner
            .get(&key.to_lowercase())
            .map(|v| v.iter().map(|s| s.as_str()).collect())
            .unwrap_or_default()
    }

    /// Set a header, replacing any existing values for that name.
    fn set(&mut self, key: &str, value: &str) {
        let k = key.to_lowercase();
        self.inner.insert(k, vec![value.to_string()]);
    }

    /// Add a header value (appends to existing values for the same name).
    fn add(&mut self, key: &str, value: &str) {
        let k = key.to_lowercase();
        self.inner.entry(k).or_default().push(value.to_string());
    }

    /// Remove all values for a header name.
    fn remove(&mut self, key: &str) {
        self.inner.shift_remove(&key.to_lowercase());
    }

    /// Check if a header is present.
    fn __contains__(&self, key: &str) -> bool {
        self.inner.contains_key(&key.to_lowercase())
    }

    /// Return all header names in insertion order.
    fn keys(&self) -> Vec<&str> {
        self.inner.keys().map(|s| s.as_str()).collect()
    }

    /// Return all first values in insertion order.
    fn values(&self) -> Vec<&str> {
        self.inner
            .values()
            .filter_map(|v| v.first())
            .map(|s| s.as_str())
            .collect()
    }

    /// Return all ``(name, first_value)`` pairs in insertion order.
    fn items(&self) -> Vec<(String, String)> {
        self.inner
            .iter()
            .filter_map(|(k, v)| v.first().map(|fv| (k.clone(), fv.clone())))
            .collect()
    }

    /// Return all ``(name, value)`` pairs, one per header instance
    /// (multi-value headers yield multiple entries).
    fn all_items(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for (k, values) in &self.inner {
            for v in values {
                out.push((k.clone(), v.clone()));
            }
        }
        out
    }

    /// Return the number of unique header names.
    fn __len__(&self) -> usize {
        self.inner.len()
    }

    fn __bool__(&self) -> bool {
        !self.inner.is_empty()
    }

    /// Convert back to a list of ``(name, value)`` tuples (the standard
    /// Rivex wire format).  Multi-value headers produce one entry per value.
    fn to_list(&self) -> Vec<(String, String)> {
        self.all_items()
    }

    /// Create from a list of ``(name, value)`` tuples (same as constructor
    /// but as a named staticmethod for explicitness).
    #[staticmethod]
    fn from_list(raw: Vec<(String, String)>) -> Self {
        Self::new(Some(raw))
    }

    /// Merge headers from another ``RustHeadersMap`` or list of tuples.
    /// Existing keys are *not* overwritten (HTTP semantics: first wins).
    #[pyo3(signature = (other))]
    fn merge(&mut self, other: &Bound<'_, PyAny>) -> PyResult<()> {
        if let Ok(map) = other.extract::<Vec<(String, String)>>() {
            for (k, v) in map {
                let key = k.to_lowercase();
                if !self.inner.contains_key(&key) {
                    self.inner.insert(key, vec![v]);
                }
            }
        } else if let Ok(headers) = other.extract::<Self>() {
            for (k, values) in &headers.inner {
                if !self.inner.contains_key(k) {
                    self.inner.insert(k.clone(), values.clone());
                }
            }
        }
        Ok(())
    }

    fn __repr__(&self) -> String {
        let items: Vec<String> = self
            .all_items()
            .iter()
            .map(|(k, v)| format!("{}: {}", k, v))
            .collect();
        format!("RustHeadersMap({})", items.join(", "))
    }
}

// ---------------------------------------------------------------------------
// Module registration
// ---------------------------------------------------------------------------

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<RustHeadersMap>()?;
    Ok(())
}
