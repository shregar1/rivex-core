use super::abstraction::ConstantTrait;

pub struct Pool;

impl Pool {
    pub const MIN_SIZE: usize = 1;
    pub const DEFAULT_SIZE: usize = 32;
    pub const MAX_SIZE: usize = 1024;

    pub const MIN_IDLE_SECS: u64 = 0;
    pub const DEFAULT_IDLE_SECS: u64 = 60;
    pub const MAX_IDLE_SECS: u64 = 3600;
}

impl ConstantTrait for Pool {
    fn kind(&self) -> &'static str {
        "Pool"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pool_bounds_ordered() {
        assert!(Pool::MIN_SIZE <= Pool::DEFAULT_SIZE);
        assert!(Pool::DEFAULT_SIZE <= Pool::MAX_SIZE);
        assert!(Pool::MIN_IDLE_SECS <= Pool::DEFAULT_IDLE_SECS);
        assert!(Pool::DEFAULT_IDLE_SECS <= Pool::MAX_IDLE_SECS);
    }
}
