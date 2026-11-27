use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;

pub struct RequestLimit;

impl RequestLimit {
    pub const DEFAULT_MAX_HEADER_SIZE: usize = 16 * 1024;
    pub const DEFAULT_MAX_HEADER_COUNT: usize = 100;
    pub const DEFAULT_MAX_URI_LENGTH: usize = 8 * 1024;
    pub const DEFAULT_MAX_QUERY_PARAMS: usize = 100;
    pub const DEFAULT_MAX_BODY_SIZE: usize = 10 * 1024 * 1024;
    pub const DEFAULT_MAX_CONNECTIONS: usize = 10_000;
}

impl ConstantTrait for RequestLimit {
    fn kind(&self) -> &'static str {
        "RequestLimit"
    }
}

impl HTTPConstantTrait for RequestLimit {
    fn http_kind(&self) -> &'static str {
        "limit"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_request_limits_positive() {
        assert!(RequestLimit::DEFAULT_MAX_HEADER_SIZE > 0);
        assert!(RequestLimit::DEFAULT_MAX_HEADER_COUNT > 0);
        assert!(RequestLimit::DEFAULT_MAX_URI_LENGTH > 0);
        assert!(RequestLimit::DEFAULT_MAX_QUERY_PARAMS > 0);
        assert!(RequestLimit::DEFAULT_MAX_BODY_SIZE > 0);
        assert!(RequestLimit::DEFAULT_MAX_CONNECTIONS > 0);
    }

    #[test]
    fn test_request_limits_ordered() {
        assert!(RequestLimit::DEFAULT_MAX_HEADER_SIZE >= RequestLimit::DEFAULT_MAX_URI_LENGTH);
        assert!(RequestLimit::DEFAULT_MAX_BODY_SIZE > RequestLimit::DEFAULT_MAX_HEADER_SIZE);
    }
}