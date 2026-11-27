//! HTTP `Date` header data structure.

use std::sync::Arc;
use std::sync::Mutex;

use bytes::Bytes;

use crate::abstraction::HTTPTrait;
use crate::data_structure::abstraction::HTTPDatastructureTrait;

/// Pre-computed HTTP `Date` header value, updated once per second.
///
/// Spawns a background thread that refreshes the cached value
/// every 1000 ms so hot-path responses can insert
/// `date: <cached>` without formatting a `DateTime` on every
/// request.
pub struct DateHeader {
    inner: Arc<Mutex<Inner>>,
}

struct Inner {
    value: Bytes,
}

impl DateHeader {
    /// Start a background thread that writes the current
    /// HTTP-date into the shared slot every second. The returned
    /// handle lets you read the latest value cheaply.
    pub fn spawn() -> Self {
        Self::builder().spawn()
    }

    /// Build a [`DateHeaderBuilder`] for configuring the
    /// refresh interval before spawning the background thread.
    pub fn builder() -> DateHeaderBuilder {
        DateHeaderBuilder::new()
    }

    /// Return the current cached `Date` header value as bytes
    /// (e.g. `b"Sun, 06 Nov 1994 08:49:37 GMT"`).
    pub fn as_bytes(&self) -> Bytes {
        let guard = self.inner.lock().expect("DateHeader lock poisoned");
        guard.value.clone()
    }

    /// Return the current cached `Date` header value as a
    /// string slice.
    pub fn as_str(&self) -> String {
        String::from_utf8_lossy(&self.as_bytes()).into_owned()
    }
}

impl HTTPTrait for DateHeader {
    fn http_kind(&self) -> &'static str {
        "http_date_header"
    }
}

impl HTTPDatastructureTrait for DateHeader {
    fn data_structure_kind(&self) -> &'static str {
        "date_header"
    }
}

/// Builder for [`DateHeader`].
pub struct DateHeaderBuilder {
    refresh: std::time::Duration,
}

impl DateHeaderBuilder {
    /// Build a fresh builder with the default 1-second refresh
    /// interval.
    pub fn new() -> Self {
        Self {
            refresh: std::time::Duration::from_secs(1),
        }
    }

    /// Override the background refresh interval.
    pub fn refresh(mut self, d: std::time::Duration) -> Self {
        self.refresh = d;
        self
    }

    /// Spawn the background thread and return the
    /// [`DateHeader`] handle.
    pub fn spawn(self) -> DateHeader {
        let inner = Arc::new(Mutex::new(Inner {
            value: rivex_utility::DateTimeUtil::encode_now(),
        }));
        let inner_clone = inner.clone();
        let refresh = self.refresh;
        std::thread::spawn(move || loop {
            std::thread::sleep(refresh);
            let new_value = rivex_utility::DateTimeUtil::encode_now();
            if let Ok(mut guard) = inner_clone.lock() {
                guard.value = new_value;
            }
        });
        DateHeader { inner }
    }
}

impl Default for DateHeaderBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format() {
        let dh = DateHeader::spawn();
        let val = dh.as_bytes();
        let s = std::str::from_utf8(&val).unwrap();
        assert!(s.ends_with(" GMT"), "bad date: {s}");
        assert_eq!(s.len(), 29, "HTTP-date must be 29 chars: {s}");
    }

    #[test]
    fn as_str() {
        let dh = DateHeader::spawn();
        let s = dh.as_str();
        assert!(s.ends_with(" GMT"));
    }

    #[test]
    fn kinds() {
        let dh = DateHeader::spawn();
        assert_eq!(dh.http_kind(), "http_date_header");
        assert_eq!(dh.data_structure_kind(), "date_header");
    }

    #[test]
    fn builder_with_custom_refresh() {
        let dh = DateHeader::builder()
            .refresh(std::time::Duration::from_millis(100))
            .spawn();
        // Just smoke-test that it runs.
        let _ = dh.as_bytes();
    }
}
