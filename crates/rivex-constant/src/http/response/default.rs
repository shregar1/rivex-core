use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;
use super::abstraction::ResponseConstantTrait;

pub struct ResponseDefault;

impl ResponseDefault {
    pub const MAX_BODY_SIZE: usize = 16 * 1024 * 1024;
    pub const MAX_HEADERS_COUNT: usize = 128;
    pub const MAX_HEADER_SIZE: usize = 64 * 1024;

    pub const CHUNK_SIZE: usize = 8192;
    pub const CHUNK_SIZE_LARGE: usize = 65536;

    pub const KEEPALIVE_SECS: u64 = 60;
    pub const IDLE_TIMEOUT_SECS: u64 = 120;
    pub const WRITE_TIMEOUT_SECS: u64 = 30;

    pub const COMPRESSION_MIN_SIZE: usize = 1024;
    pub const COMPRESSION_LEVEL: u32 = 6;

    pub const CACHE_TTL_SECS: u64 = 300;
}

impl ConstantTrait for ResponseDefault {
    fn kind(&self) -> &'static str {
        "ResponseDefault"
    }
}

impl HTTPConstantTrait for ResponseDefault {
    fn http_kind(&self) -> &'static str {
        "default"
    }
}

impl ResponseConstantTrait for ResponseDefault {
    fn response_kind(&self) -> &'static str {
        "default"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chunk_sizes() {
        assert!(ResponseDefault::CHUNK_SIZE > 0);
        assert!(ResponseDefault::CHUNK_SIZE_LARGE >= ResponseDefault::CHUNK_SIZE);
    }

    #[test]
    fn test_timeouts_positive() {
        assert!(ResponseDefault::KEEPALIVE_SECS > 0);
        assert!(ResponseDefault::WRITE_TIMEOUT_SECS > 0);
        assert!(ResponseDefault::IDLE_TIMEOUT_SECS > 0);
    }

    #[test]
    fn test_compression() {
        assert!(ResponseDefault::COMPRESSION_LEVEL >= 1);
        assert!(ResponseDefault::COMPRESSION_LEVEL <= 9);
    }
}
