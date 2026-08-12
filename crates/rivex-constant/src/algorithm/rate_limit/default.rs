use crate::abstraction::ConstantTrait;

use super::abstraction::RateLimitConstantTrait;

pub struct RateLimitDefault;

impl RateLimitDefault {
    pub const RPS: u32 = 1000;
    pub const BURST: u32 = 2000;
    pub const WINDOW_SECS: u64 = 60;
}

impl ConstantTrait for RateLimitDefault {
    fn kind(&self) -> &'static str {
        "RateLimitDefault"
    }
}

impl RateLimitConstantTrait for RateLimitDefault {
    fn rl_kind(&self) -> &'static str {
        "default"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_defaults() {
        assert!(RateLimitDefault::RPS > 0);
        assert!(RateLimitDefault::BURST >= RateLimitDefault::RPS);
        assert!(RateLimitDefault::WINDOW_SECS > 0);
    }
}
