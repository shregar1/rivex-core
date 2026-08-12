use crate::abstraction::ConstantTrait;

use super::abstraction::CacheConstantTrait;

pub struct CacheDescription;

impl CacheDescription {
    pub const READ: &str =
        "Look up a key in the cache and return its value if present, otherwise miss and signal the caller to compute it.";
    pub const WRITE: &str =
        "Insert or replace an entry in the cache, optionally with a TTL. Subsequent reads for the same key return the stored value.";
    pub const INVALIDATE: &str =
        "Remove a single entry from the cache, forcing the next read to recompute the value.";
    pub const REFRESH: &str =
        "Re-fetch the underlying value for a key and update its TTL without removing the entry, preventing thundering herds.";
    pub const CLEAR: &str = "Remove every entry from the cache, resetting it to an empty state.";
    pub const EXISTS: &str =
        "Check whether a key is present in the cache without retrieving its value.";
}

impl ConstantTrait for CacheDescription {
    fn kind(&self) -> &'static str {
        "CacheDescription"
    }
}

impl CacheConstantTrait for CacheDescription {
    fn cache_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!CacheDescription::READ.is_empty());
        assert!(!CacheDescription::WRITE.is_empty());
        assert!(!CacheDescription::CLEAR.is_empty());
    }
}
