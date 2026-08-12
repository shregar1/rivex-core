use crate::abstraction::ConstantTrait;

use super::abstraction::RateLimitConstantTrait;

pub struct RateLimitCode;

impl RateLimitCode {
    pub const MIN_RPS: u32 = 1;
    pub const MAX_RPS: u32 = 1_000_000;
    pub const MIN_BURST: u32 = 1;
    pub const MAX_BURST: u32 = 1_000_000;
    pub const MIN_WINDOW_SECS: u64 = 1;
    pub const MAX_WINDOW_SECS: u64 = 86_400;
}

impl ConstantTrait for RateLimitCode {
    fn kind(&self) -> &'static str {
        "RateLimitCode"
    }
}

impl RateLimitConstantTrait for RateLimitCode {
    fn rl_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_code_ranges_ordered() {
        assert!(RateLimitCode::MIN_RPS <= RateLimitCode::MAX_RPS);
        assert!(RateLimitCode::MIN_BURST <= RateLimitCode::MAX_BURST);
        assert!(RateLimitCode::MIN_WINDOW_SECS <= RateLimitCode::MAX_WINDOW_SECS);
    }
}
