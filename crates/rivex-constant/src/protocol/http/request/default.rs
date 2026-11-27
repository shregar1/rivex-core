use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;
use super::abstraction::RequestConstantTrait;

pub struct RequestDefault;

impl RequestDefault {
    pub const MAX_HEADER_SIZE: usize = 64 * 1024;
    pub const MAX_BODY_SIZE: usize = 16 * 1024 * 1024;
    pub const MAX_HEADERS_COUNT: usize = 128;
    pub const MAX_URI_LENGTH: usize = 8192;
    pub const MAX_METHOD_LENGTH: usize = 16;
    pub const MAX_REQUEST_LINE: usize = Self::MAX_URI_LENGTH + Self::MAX_METHOD_LENGTH + 16;

    pub const BODY_LIMIT: usize = 1024 * 1024;
    pub const MULTIPART_MEM_LIMIT: usize = 8 * 1024 * 1024;
    pub const MULTIPART_FILE_LIMIT: usize = 100 * 1024 * 1024;
}

impl ConstantTrait for RequestDefault {
    fn kind(&self) -> &'static str {
        "RequestDefault"
    }
}

impl HTTPConstantTrait for RequestDefault {
    fn http_kind(&self) -> &'static str {
        "default"
    }
}

impl RequestConstantTrait for RequestDefault {
    fn request_kind(&self) -> &'static str {
        "default"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_body_limits_ordered() {
        assert!(RequestDefault::BODY_LIMIT > 0);
        assert!(RequestDefault::MAX_BODY_SIZE >= RequestDefault::BODY_LIMIT);
    }

    #[test]
    fn test_multipart_limits_ordered() {
        assert!(RequestDefault::MULTIPART_MEM_LIMIT > 0);
        assert!(RequestDefault::MULTIPART_FILE_LIMIT >= RequestDefault::MULTIPART_MEM_LIMIT);
    }
}
