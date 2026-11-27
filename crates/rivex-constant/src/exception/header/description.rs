use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::HeaderExceptionConstantTrait;
use super::super::abstraction::ExceptionConstantTrait;

pub struct HeaderExceptionDescription;

impl HeaderExceptionDescription {
    pub const CODE: &str =
        "Header that carries the machine-readable exception code (typically a short, snake-cased identifier).";
    pub const REQUEST_ID: &str =
        "Header that carries the per-request correlation ID, used to trace the exception across services.";
}

impl ConstantTrait for HeaderExceptionDescription {
    fn kind(&self) -> &'static str {
        "HeaderExceptionDescription"
    }
}

impl HTTPConstantTrait for HeaderExceptionDescription {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for HeaderExceptionDescription {
    fn exception_kind(&self) -> &'static str {
        "header"
    }
}

impl HeaderExceptionConstantTrait for HeaderExceptionDescription {
    fn header_exception_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_descriptions() {
        assert!(!HeaderExceptionDescription::CODE.is_empty());
        assert!(!HeaderExceptionDescription::REQUEST_ID.is_empty());
    }
}
