use crate::abstraction::ConstantTrait;

use super::abstraction::CacheConstantTrait;

pub struct CacheDefault;

impl CacheDefault {
    pub const TTL_SECS: u64 = 300;
    pub const MAX_ENTRIES: usize = 10_000;
}

impl ConstantTrait for CacheDefault {
    fn kind(&self) -> &'static str {
        "CacheDefault"
    }
}

impl CacheConstantTrait for CacheDefault {
    fn cache_kind(&self) -> &'static str {
        "default"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_defaults() {
        assert_eq!(CacheDefault::TTL_SECS, 300);
        assert_eq!(CacheDefault::MAX_ENTRIES, 10_000);
    }

    #[test]
    fn test_defaults_ordered() {
        assert!(CacheDefault::TTL_SECS > 0);
        assert!(CacheDefault::MAX_ENTRIES > 0);
    }
}
