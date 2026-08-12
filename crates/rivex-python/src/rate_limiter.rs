use std::time::Instant;

use dashmap::DashMap;
use pyo3::prelude::*;

#[pyclass(name = "TokenBucket")]
pub struct PyTokenBucket {
    buckets: DashMap<String, (Instant, f64)>,
    rate: f64,
    per_seconds: f64,
}

#[pymethods]
impl PyTokenBucket {
    #[new]
    #[pyo3(signature = (rate, per=60.0))]
    fn new(rate: f64, per: f64) -> Self {
        PyTokenBucket {
            buckets: DashMap::new(),
            rate,
            per_seconds: per,
        }
    }

    /// Check if a request for *key* is allowed.
    ///
    /// Returns ``True`` if the request is under the rate limit (consumes
    /// one token), ``False`` if the bucket is empty (rate limited).
    fn check(&self, key: &str) -> bool {
        let now = Instant::now();
        let mut entry = self.buckets.entry(key.to_string()).or_insert_with(|| {
            (now, self.rate)
        });
        let (ref mut last, ref mut tokens) = entry.value_mut();
        let elapsed = now.duration_since(*last).as_secs_f64();
        let refill = elapsed * (self.rate / self.per_seconds);
        *tokens = (self.rate).min(*tokens + refill);
        *last = now;

        if *tokens >= 1.0 {
            *tokens -= 1.0;
            true
        } else {
            false
        }
    }

    /// Return the number of tokens remaining for *key*.
    fn remaining(&self, key: &str) -> f64 {
        let now = Instant::now();
        match self.buckets.get(key) {
            Some(entry) => {
                let (last, tokens) = entry.value();
                let elapsed = now.duration_since(*last).as_secs_f64();
                let refill = elapsed * (self.rate / self.per_seconds);
                (self.rate).min(*tokens + refill)
            }
            None => self.rate,
        }
    }

    /// Batch variant of :meth:`check`.
    ///
    /// Consumes one token per key and returns one boolean per input key in
    /// the same order: ``True`` if the request is allowed (token consumed),
    /// ``False`` if rate-limited (no token consumed). Empty input returns
    /// an empty list.
    ///
    /// Why batch: collapses N Python→Rust crossings into a single FFI
    /// call, which dominates per-request latency for callers that already
    /// have a list of keys ready (bulk endpoints, prefetch, admin tools).
    fn check_many(&self, keys: Vec<String>) -> Vec<bool> {
        let now = Instant::now();
        let rate = self.rate;
        let per_seconds = self.per_seconds;
        let refill_rate = rate / per_seconds;
        keys.into_iter()
            .map(|key| {
                let mut entry = self
                    .buckets
                    .entry(key)
                    .or_insert_with(|| (now, rate));
                let (ref mut last, ref mut tokens) = entry.value_mut();
                let elapsed = now.duration_since(*last).as_secs_f64();
                *tokens = rate.min(*tokens + elapsed * refill_rate);
                *last = now;
                if *tokens >= 1.0 {
                    *tokens -= 1.0;
                    true
                } else {
                    false
                }
            })
            .collect()
    }

    /// Batch variant of :meth:`remaining`. Returns the live token count per
    /// key in the same order; never mutates state.
    fn remaining_many(&self, keys: Vec<String>) -> Vec<f64> {
        let now = Instant::now();
        let rate = self.rate;
        let per_seconds = self.per_seconds;
        let refill_rate = rate / per_seconds;
        keys.into_iter()
            .map(|key| match self.buckets.get(&key) {
                Some(entry) => {
                    let (last, tokens) = entry.value();
                    let elapsed = now.duration_since(*last).as_secs_f64();
                    rate.min(*tokens + elapsed * refill_rate)
                }
                None => rate,
            })
            .collect()
    }

    /// Remove a key from the rate limiter state.
    fn delete(&self, key: &str) -> bool {
        self.buckets.remove(key).is_some()
    }

    /// Clear all rate limiter state.
    fn clear(&self) {
        self.buckets.clear();
    }

    /// Return the number of tracked keys.
    fn len(&self) -> usize {
        self.buckets.len()
    }
}

#[pyclass(name = "SlidingWindow")]
pub struct PySlidingWindow {
    windows: DashMap<String, Vec<f64>>,
    max_requests: usize,
    window_seconds: f64,
}

#[pymethods]
impl PySlidingWindow {
    #[new]
    #[pyo3(signature = (max_requests, window=60.0))]
    fn new(max_requests: usize, window: f64) -> Self {
        PySlidingWindow {
            windows: DashMap::new(),
            max_requests,
            window_seconds: window,
        }
    }

    /// Register a request for *key*. Returns ``True`` if under limit.
    fn allow(&self, key: &str) -> bool {
        let now = timestamp();
        let cutoff = now - self.window_seconds;
        let mut entry = self.windows.entry(key.to_string()).or_default();
        let timestamps = entry.value_mut();
        timestamps.retain(|&t| t > cutoff);
        if timestamps.len() < self.max_requests {
            timestamps.push(now);
            true
        } else {
            false
        }
    }

    /// Number of requests still allowed in the current window.
    fn get_remaining(&self, key: &str) -> usize {
        let now = timestamp();
        let cutoff = now - self.window_seconds;
        match self.windows.get(key) {
            Some(entry) => {
                let count = entry.value().iter().filter(|&&t| t > cutoff).count();
                self.max_requests.saturating_sub(count)
            }
            None => self.max_requests,
        }
    }

    /// Batch variant of :meth:`allow`.
    ///
    /// Registers one timestamp per key and returns one boolean per input
    /// key in the same order: ``True`` if the request is allowed (timestamp
    /// recorded), ``False`` if rate-limited (no timestamp recorded).
    ///
    /// Why batch: collapses N Python→Rust crossings into a single FFI
    /// call, which dominates per-call latency for callers that already
    /// have a list of keys ready (bulk endpoints, prefetch, admin tools).
    fn allow_many(&self, keys: Vec<String>) -> Vec<bool> {
        let now = timestamp();
        let cutoff = now - self.window_seconds;
        let max_requests = self.max_requests;
        keys.into_iter()
            .map(|key| {
                let mut entry = self.windows.entry(key).or_default();
                let timestamps = entry.value_mut();
                timestamps.retain(|&t| t > cutoff);
                if timestamps.len() < max_requests {
                    timestamps.push(now);
                    true
                } else {
                    false
                }
            })
            .collect()
    }

    /// Batch variant of :meth:`get_remaining`. Returns the live remaining
    /// count per key in the same order; never mutates state.
    fn get_remaining_many(&self, keys: Vec<String>) -> Vec<usize> {
        let now = timestamp();
        let cutoff = now - self.window_seconds;
        let max_requests = self.max_requests;
        keys.into_iter()
            .map(|key| match self.windows.get(&key) {
                Some(entry) => {
                    let count = entry.value().iter().filter(|&&t| t > cutoff).count();
                    max_requests.saturating_sub(count)
                }
                None => max_requests,
            })
            .collect()
    }

    /// Time in seconds until the window resets (oldest entry expires).
    fn time_to_reset(&self, key: &str) -> f64 {
        let now = timestamp();
        let cutoff = now - self.window_seconds;
        match self.windows.get(key) {
            Some(entry) => {
                let oldest = entry
                    .value()
                    .iter()
                    .copied()
                    .filter(|&t| t > cutoff)
                    .min_by(|a, b| a.partial_cmp(b).unwrap());
                match oldest {
                    Some(t) => (t + self.window_seconds - now).max(0.0),
                    None => 0.0,
                }
            }
            None => 0.0,
        }
    }

    fn delete(&self, key: &str) -> bool {
        self.windows.remove(key).is_some()
    }

    fn clear(&self) {
        self.windows.clear();
    }

    fn len(&self) -> usize {
        self.windows.len()
    }
}

fn timestamp() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64()
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyTokenBucket>()?;
    m.add_class::<PySlidingWindow>()?;
    Ok(())
}
