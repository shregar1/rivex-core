use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::MiscellaneousExceptionConstantTrait;
use super::super::abstraction::ExceptionConstantTrait;

pub struct MiscellaneousExceptionCode;

impl MiscellaneousExceptionCode {
    pub const ROUTING: &str = "routing_error";
    pub const PARSE: &str = "parse_error";
    pub const SERIALIZATION: &str = "serialization_error";
    pub const DESERIALIZATION: &str = "deserialization_error";
    pub const CONFIG: &str = "config_error";
    pub const IO: &str = "io_error";
    pub const CRYPTO: &str = "crypto_error";
    pub const PROTOCOL: &str = "protocol_error";
}

impl ConstantTrait for MiscellaneousExceptionCode {
    fn kind(&self) -> &'static str {
        "MiscellaneousExceptionCode"
    }
}

impl HTTPConstantTrait for MiscellaneousExceptionCode {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for MiscellaneousExceptionCode {
    fn exception_kind(&self) -> &'static str {
        "misc"
    }
}

impl MiscellaneousExceptionConstantTrait for MiscellaneousExceptionCode {
    fn misc_exception_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_misc_errors() {
        assert_eq!(MiscellaneousExceptionCode::ROUTING, "routing_error");
        assert_eq!(MiscellaneousExceptionCode::PARSE, "parse_error");
        assert_eq!(MiscellaneousExceptionCode::CRYPTO, "crypto_error");
    }
}
