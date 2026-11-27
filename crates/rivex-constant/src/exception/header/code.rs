use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::HeaderExceptionConstantTrait;
use super::super::abstraction::ExceptionConstantTrait;

pub struct HeaderExceptionCode;

impl HeaderExceptionCode {
    pub const CODE: &str = "x-error-code";
    pub const REQUEST_ID: &str = "x-request-id";
}

impl ConstantTrait for HeaderExceptionCode {
    fn kind(&self) -> &'static str {
        "HeaderExceptionCode"
    }
}

impl HTTPConstantTrait for HeaderExceptionCode {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for HeaderExceptionCode {
    fn exception_kind(&self) -> &'static str {
        "header"
    }
}

impl HeaderExceptionConstantTrait for HeaderExceptionCode {
    fn header_exception_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_exceptions() {
        assert_eq!(HeaderExceptionCode::CODE, "x-error-code");
        assert_eq!(HeaderExceptionCode::REQUEST_ID, "x-request-id");
    }
}
