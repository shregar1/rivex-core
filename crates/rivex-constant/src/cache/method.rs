use crate::abstraction::ConstantTrait;

use super::abstraction::CacheConstantTrait;

pub struct CacheMethod;

impl CacheMethod {
    pub const READ: &str = "read";
    pub const WRITE: &str = "write";
    pub const INVALIDATE: &str = "invalidate";
    pub const REFRESH: &str = "refresh";
    pub const CLEAR: &str = "clear";
    pub const EXISTS: &str = "exists";
}

impl ConstantTrait for CacheMethod {
    fn kind(&self) -> &'static str {
        "CacheMethod"
    }
}

impl CacheConstantTrait for CacheMethod {
    fn cache_kind(&self) -> &'static str {
        "method"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_methods() {
        assert_eq!(CacheMethod::READ, "read");
        assert_eq!(CacheMethod::WRITE, "write");
        assert_eq!(CacheMethod::INVALIDATE, "invalidate");
        assert_eq!(CacheMethod::CLEAR, "clear");
    }
}
