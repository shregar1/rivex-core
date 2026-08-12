use super::abstraction::ConstantTrait;

pub struct Thread;

impl Thread {
    pub const MIN_WORKER_THREADS: usize = 0;
    pub const MAX_WORKER_THREADS: usize = 256;
    pub const DEFAULT_WORKER_THREADS: usize = 0;

    pub const MIN_BLOCKING_THREADS: usize = 32;
    pub const MAX_BLOCKING_THREADS: usize = 4096;
    pub const DEFAULT_BLOCKING_THREADS: usize = 512;

    pub const MIN_STACK_SIZE: usize = 512 * 1024;
    pub const DEFAULT_STACK_SIZE: usize = 2 * 1024 * 1024;
    pub const MAX_STACK_SIZE: usize = 16 * 1024 * 1024;
}

impl ConstantTrait for Thread {
    fn kind(&self) -> &'static str {
        "Thread"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thread_bounds_ordered() {
        assert!(Thread::MIN_WORKER_THREADS <= Thread::DEFAULT_WORKER_THREADS);
        assert!(Thread::DEFAULT_WORKER_THREADS <= Thread::MAX_WORKER_THREADS);
        assert!(Thread::MIN_BLOCKING_THREADS <= Thread::DEFAULT_BLOCKING_THREADS);
        assert!(Thread::DEFAULT_BLOCKING_THREADS <= Thread::MAX_BLOCKING_THREADS);
        assert!(Thread::MIN_STACK_SIZE <= Thread::DEFAULT_STACK_SIZE);
        assert!(Thread::DEFAULT_STACK_SIZE <= Thread::MAX_STACK_SIZE);
    }
}
