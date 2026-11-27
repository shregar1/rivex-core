use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;

pub struct RetryHeader;

impl RetryHeader {
    pub const RETRY_AFTER: &str = "retry-after";
    pub const RETRY_AFTER_DATE_FORMAT: &str = "%a, %d %b %Y %H:%M:%S GMT";
}

impl ConstantTrait for RetryHeader {
    fn kind(&self) -> &'static str {
        "RetryHeader"
    }
}

impl HTTPConstantTrait for RetryHeader {
    fn http_kind(&self) -> &'static str {
        "retry"
    }
}

pub struct Backoff;

impl Backoff {
    pub const BASE: f64 = 2.0;
    pub const JITTER_RATIO: f64 = 0.1;
    pub const DEFAULT_INITIAL_DELAY_MS: u64 = 100;
    pub const DEFAULT_MAX_DELAY_SECS: u64 = 30;
    pub const DEFAULT_MAX_ATTEMPTS: u32 = 5;
}

impl ConstantTrait for Backoff {
    fn kind(&self) -> &'static str {
        "Backoff"
    }
}

impl HTTPConstantTrait for Backoff {
    fn http_kind(&self) -> &'static str {
        "retry"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_retry_headers() {
        assert_eq!(RetryHeader::RETRY_AFTER, "retry-after");
    }

    #[test]
    fn test_backoff_defaults() {
        assert_eq!(Backoff::BASE, 2.0);
        assert_eq!(Backoff::JITTER_RATIO, 0.1);
        assert_eq!(Backoff::DEFAULT_INITIAL_DELAY_MS, 100);
        assert_eq!(Backoff::DEFAULT_MAX_DELAY_SECS, 30);
        assert_eq!(Backoff::DEFAULT_MAX_ATTEMPTS, 5);
    }
}