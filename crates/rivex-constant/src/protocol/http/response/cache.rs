use crate::abstraction::ConstantTrait;

pub struct ResponseCache;

impl ResponseCache {

    pub const EXPIRES: &str = "expires";
    pub const CACHE_CONTROL: &str = "cache-control";
    pub const DATE: &str = "date";
}

impl ConstantTrait for ResponseCache {
    fn kind(&self) -> &'static str {
        "ResponseCache"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache() {
        assert_eq!(ResponseCache::DATE, "date");
        assert_eq!(ResponseCache::EXPIRES, "expires");
        assert_eq!(ResponseCache::CACHE_CONTROL, "cache-control");
    }
}
