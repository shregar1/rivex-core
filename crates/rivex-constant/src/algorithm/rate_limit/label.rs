use crate::abstraction::ConstantTrait;

use super::abstraction::RateLimitConstantTrait;

pub struct RateLimitLabel;

impl RateLimitLabel {
    pub const RPS: &str = "requests per second";
    pub const BURST: &str = "burst capacity";
    pub const WINDOW: &str = "time window";
    pub const TOKEN_BUCKET: &str = "token bucket";
    pub const LEAKY_BUCKET: &str = "leaky bucket";
    pub const SLIDING_WINDOW: &str = "sliding window";
}

impl ConstantTrait for RateLimitLabel {
    fn kind(&self) -> &'static str {
        "RateLimitLabel"
    }
}

impl RateLimitConstantTrait for RateLimitLabel {
    fn rl_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_labels_non_empty() {
        assert!(!RateLimitLabel::RPS.is_empty());
        assert!(!RateLimitLabel::BURST.is_empty());
        assert!(!RateLimitLabel::WINDOW.is_empty());
    }
}
