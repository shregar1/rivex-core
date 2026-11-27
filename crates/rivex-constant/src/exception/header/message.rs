use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::HeaderExceptionConstantTrait;
use super::super::abstraction::ExceptionConstantTrait;

pub struct HeaderExceptionMessage;

impl HeaderExceptionMessage {
    pub const CODE: &str = "The HTTP header that carries the machine-readable exception code.";
    pub const REQUEST_ID: &str = "The HTTP header that carries the request ID for tracing.";
}

impl ConstantTrait for HeaderExceptionMessage {
    fn kind(&self) -> &'static str {
        "HeaderExceptionMessage"
    }
}

impl HTTPConstantTrait for HeaderExceptionMessage {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for HeaderExceptionMessage {
    fn exception_kind(&self) -> &'static str {
        "header"
    }
}

impl HeaderExceptionConstantTrait for HeaderExceptionMessage {
    fn header_exception_kind(&self) -> &'static str {
        "message"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_messages() {
        assert!(!HeaderExceptionMessage::CODE.is_empty());
        assert!(!HeaderExceptionMessage::REQUEST_ID.is_empty());
    }
}
