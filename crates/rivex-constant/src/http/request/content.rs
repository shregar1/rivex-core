use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;
use super::abstraction::RequestConstantTrait;

pub struct RequestContent;

impl RequestContent {
    pub const CONTENT_TYPE: &str = "content-type";
    pub const CONTENT_LENGTH: &str = "content-length";
    pub const CONTENT_ENCODING: &str = "content-encoding";
    pub const TRANSFER_ENCODING: &str = "transfer-encoding";
}

impl ConstantTrait for RequestContent {
    fn kind(&self) -> &'static str {
        "RequestContent"
    }
}

impl HTTPConstantTrait for RequestContent {
    fn http_kind(&self) -> &'static str {
        "content"
    }
}

impl RequestConstantTrait for RequestContent {
    fn request_kind(&self) -> &'static str {
        "content"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_content_headers() {
        assert_eq!(RequestContent::CONTENT_TYPE, "content-type");
        assert_eq!(RequestContent::CONTENT_LENGTH, "content-length");
        assert_eq!(RequestContent::CONTENT_ENCODING, "content-encoding");
        assert_eq!(RequestContent::TRANSFER_ENCODING, "transfer-encoding");
    }
}
