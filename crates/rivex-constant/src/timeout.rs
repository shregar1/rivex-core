use super::abstraction::ConstantTrait;

pub struct Timeout;

impl Timeout {
    pub const MIN_READ_TIMEOUT_SECS: u64 = 1;
    pub const DEFAULT_READ_TIMEOUT_SECS: u64 = 30;
    pub const MAX_READ_TIMEOUT_SECS: u64 = 600;

    pub const MIN_WRITE_TIMEOUT_SECS: u64 = 1;
    pub const DEFAULT_WRITE_TIMEOUT_SECS: u64 = 30;
    pub const MAX_WRITE_TIMEOUT_SECS: u64 = 600;

    pub const MIN_KEEPALIVE_TIMEOUT_SECS: u64 = 1;
    pub const DEFAULT_KEEPALIVE_TIMEOUT_SECS: u64 = 60;
    pub const MAX_KEEPALIVE_TIMEOUT_SECS: u64 = 3600;

    pub const MIN_REQUEST_TIMEOUT_SECS: u64 = 1;
    pub const DEFAULT_REQUEST_TIMEOUT_SECS: u64 = 60;
    pub const MAX_REQUEST_TIMEOUT_SECS: u64 = 3600;

    pub const MIN_SHUTDOWN_TIMEOUT_SECS: u64 = 1;
    pub const DEFAULT_SHUTDOWN_TIMEOUT_SECS: u64 = 30;
    pub const MAX_SHUTDOWN_TIMEOUT_SECS: u64 = 600;

    pub const MIN_IDLE_TIMEOUT_SECS: u64 = 1;
    pub const DEFAULT_IDLE_TIMEOUT_SECS: u64 = 120;
    pub const MAX_IDLE_TIMEOUT_SECS: u64 = 3600;
}

impl ConstantTrait for Timeout {
    fn kind(&self) -> &'static str {
        "Timeout"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timeouts_positive() {
        assert!(Timeout::DEFAULT_READ_TIMEOUT_SECS > 0);
        assert!(Timeout::DEFAULT_WRITE_TIMEOUT_SECS > 0);
        assert!(Timeout::DEFAULT_KEEPALIVE_TIMEOUT_SECS > 0);
    }

    #[test]
    fn test_timeout_bounds_ordered() {
        assert!(Timeout::MIN_READ_TIMEOUT_SECS <= Timeout::DEFAULT_READ_TIMEOUT_SECS);
        assert!(Timeout::DEFAULT_READ_TIMEOUT_SECS <= Timeout::MAX_READ_TIMEOUT_SECS);
        assert!(Timeout::MIN_IDLE_TIMEOUT_SECS <= Timeout::DEFAULT_IDLE_TIMEOUT_SECS);
        assert!(Timeout::DEFAULT_IDLE_TIMEOUT_SECS <= Timeout::MAX_IDLE_TIMEOUT_SECS);
    }
}
