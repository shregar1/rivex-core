use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::HeaderExceptionConstantTrait;
use super::super::abstraction::ExceptionConstantTrait;

pub struct HeaderExceptionLabel;

impl HeaderExceptionLabel {
    pub const CODE: &str = "Error Code";
    pub const REQUEST_ID: &str = "Request ID";
}

impl ConstantTrait for HeaderExceptionLabel {
    fn kind(&self) -> &'static str {
        "HeaderExceptionLabel"
    }
}

impl HTTPConstantTrait for HeaderExceptionLabel {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for HeaderExceptionLabel {
    fn exception_kind(&self) -> &'static str {
        "header"
    }
}

impl HeaderExceptionConstantTrait for HeaderExceptionLabel {
    fn header_exception_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_labels() {
        assert_eq!(HeaderExceptionLabel::CODE, "Error Code");
        assert_eq!(HeaderExceptionLabel::REQUEST_ID, "Request ID");
    }
}
