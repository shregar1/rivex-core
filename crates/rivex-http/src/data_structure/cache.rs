//! HTTP cache data structure (cache key + value + TTL).

use crate::abstraction::HTTPTrait;
use crate::data_structure::abstraction::{DataStructureBuilderTrait, HTTPDatastructureTrait};

/// HTTP cache entry (key + value + optional TTL in seconds).
pub struct Cache {
    key: String,
    value: String,
    ttl_secs: Option<u64>,
}

/// Builder for [`Cache`].
pub struct CacheBuilder {
    key: String,
    value: String,
    ttl_secs: Option<u64>,
}

impl HTTPTrait for Cache {
    fn http_kind(&self) -> &'static str {
        "http_cache"
    }
}

impl HTTPDatastructureTrait for Cache {
    fn data_structure_kind(&self) -> &'static str {
        "cache"
    }
}

impl Cache {
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self { key: key.into(), value: value.into(), ttl_secs: None }
    }

    /// Start a new builder.
    pub fn builder() -> CacheBuilder { CacheBuilder::new() }

    /// Chained setter for `ttl_secs`.
    pub fn with_ttl(mut self, secs: u64) -> Self {
        self.ttl_secs = Some(secs);
        self
    }

    pub fn key(&self) -> &str { &self.key }
    pub fn value(&self) -> &str { &self.value }
    pub fn ttl_secs(&self) -> Option<u64> { self.ttl_secs }
    pub fn is_expired(&self) -> bool { false }
}

impl CacheBuilder {
    pub fn new() -> Self { Self::default() }
    pub fn key(mut self, v: impl Into<String>) -> Self { self.key = v.into(); self }
    pub fn value(mut self, v: impl Into<String>) -> Self { self.value = v.into(); self }
    pub fn ttl_secs(mut self, v: u64) -> Self { self.ttl_secs = Some(v); self }
}

impl Default for CacheBuilder {
    fn default() -> Self { Self { key: String::new(), value: String::new(), ttl_secs: None } }
}

impl DataStructureBuilderTrait for CacheBuilder {
    type Output = Cache;
    fn build(self) -> Cache {
        Cache { key: self.key, value: self.value, ttl_secs: self.ttl_secs }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accessors() {
        let c = Cache::new("user:42", "{...}").with_ttl(60);
        assert_eq!(c.key(), "user:42");
        assert_eq!(c.value(), "{...}");
        assert_eq!(c.ttl_secs(), Some(60));
    }
    #[test]
    fn kinds() {
        let c = Cache::new("k", "v");
        assert_eq!(c.http_kind(), "http_cache");
        assert_eq!(c.data_structure_kind(), "cache");
    }
    #[test]
    fn builder() {
        let c = Cache::builder().key("session:abc").value("payload").ttl_secs(120).build();
        assert_eq!(c.key(), "session:abc");
        assert_eq!(c.value(), "payload");
        assert_eq!(c.ttl_secs(), Some(120));
    }
}
