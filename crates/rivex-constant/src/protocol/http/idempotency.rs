use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;

pub struct Idempotency;

impl Idempotency {
    pub const IDEMPOTENCY_KEY: &str = "idempotency-key";
    pub const REPLAYED: &str = "idempotency-replayed";
    pub const DEFAULT_REPLAY_WINDOW_SECS: u64 = 86_400;
    pub const DEFAULT_MAX_KEYS_PER_CLIENT: usize = 1_000;
}

impl ConstantTrait for Idempotency {
    fn kind(&self) -> &'static str {
        "Idempotency"
    }
}

impl HTTPConstantTrait for Idempotency {
    fn http_kind(&self) -> &'static str {
        "idempotency"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_idempotency_headers() {
        assert_eq!(Idempotency::IDEMPOTENCY_KEY, "idempotency-key");
        assert_eq!(Idempotency::REPLAYED, "idempotency-replayed");
    }

    #[test]
    fn test_idempotency_defaults() {
        assert_eq!(Idempotency::DEFAULT_REPLAY_WINDOW_SECS, 86_400);
        assert!(Idempotency::DEFAULT_MAX_KEYS_PER_CLIENT > 0);
    }
}