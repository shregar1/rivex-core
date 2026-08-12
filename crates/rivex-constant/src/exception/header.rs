use crate::abstraction::ConstantTrait;

use crate::http::abstraction::HTTPConstantTrait;

pub struct HeaderException;

impl HeaderException {
    pub const CODE: &str = "x-error-code";
    pub const REQUEST_ID: &str = "x-request-id";
}

impl ConstantTrait for HeaderException {
    fn kind(&self) -> &'static str {
        "HeaderException"
    }
}

impl HTTPConstantTrait for HeaderException {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

use super::abstraction::ExceptionConstantTrait;

impl ExceptionConstantTrait for HeaderException {
    fn exception_kind(&self) -> &'static str {
        "header"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_exceptions() {
        assert_eq!(HeaderException::CODE, "x-error-code");
        assert_eq!(HeaderException::REQUEST_ID, "x-request-id");
    }
}
