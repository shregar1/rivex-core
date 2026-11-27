use crate::abstraction::ConstantTrait;

use super::abstraction::CacheConstantTrait;

/// TTL presets (in seconds) used across the framework: cache
/// middleware, response cache on route records, etc.
pub struct CacheTTL;

impl CacheTTL {
    pub const FIVE_SECONDS: u32 = 5;
    pub const ONE_MINUTE: u32 = 60;
    pub const FIVE_MINUTES: u32 = 300;
    pub const FIFTEEN_MINUTES: u32 = 900;
    pub const ONE_HOUR: u32 = 3600;
    pub const ONE_DAY: u32 = 86400;
}

impl ConstantTrait for CacheTTL {
    fn kind(&self) -> &'static str {
        "CacheTTL"
    }
}

impl CacheConstantTrait for CacheTTL {
    fn cache_kind(&self) -> &'static str {
        "ttl"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ttl_presets_in_seconds() {
        assert_eq!(CacheTTL::FIVE_SECONDS, 5);
        assert_eq!(CacheTTL::ONE_MINUTE, 60);
        assert_eq!(CacheTTL::FIVE_MINUTES, 300);
        assert_eq!(CacheTTL::FIFTEEN_MINUTES, 900);
        assert_eq!(CacheTTL::ONE_HOUR, 3600);
        assert_eq!(CacheTTL::ONE_DAY, 86400);
    }

    #[test]
    fn test_ttl_presets_ordered() {
        assert!(CacheTTL::FIVE_SECONDS < CacheTTL::ONE_MINUTE);
        assert!(CacheTTL::ONE_MINUTE < CacheTTL::FIVE_MINUTES);
        assert!(CacheTTL::FIVE_MINUTES < CacheTTL::FIFTEEN_MINUTES);
        assert!(CacheTTL::FIFTEEN_MINUTES < CacheTTL::ONE_HOUR);
        assert!(CacheTTL::ONE_HOUR < CacheTTL::ONE_DAY);
    }
}
