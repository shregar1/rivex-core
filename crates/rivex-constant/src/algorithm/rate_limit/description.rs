use crate::abstraction::ConstantTrait;

use super::abstraction::RateLimitConstantTrait;

pub struct RateLimitDescription;

impl RateLimitDescription {
    pub const RPS: &str =
        "Sustained number of requests a client is permitted to make per second over the time window.";
    pub const BURST: &str =
        "Maximum number of requests a client may issue in a short burst before the rate limiter starts rejecting.";
    pub const WINDOW: &str =
        "Length of the time window over which the rate limit is computed.";
    pub const TOKEN_BUCKET: &str =
        "Algorithm where the bucket accumulates tokens at the configured rate and each request consumes one token.";
    pub const LEAKY_BUCKET: &str =
        "Algorithm where requests drip out of the bucket at a constant rate regardless of input bursts.";
    pub const SLIDING_WINDOW: &str =
        "Algorithm that tracks request counts over a rolling time window rather than fixed buckets.";
}

impl ConstantTrait for RateLimitDescription {
    fn kind(&self) -> &'static str {
        "RateLimitDescription"
    }
}

impl RateLimitConstantTrait for RateLimitDescription {
    fn rl_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!RateLimitDescription::RPS.is_empty());
        assert!(!RateLimitDescription::BURST.is_empty());
    }
}
