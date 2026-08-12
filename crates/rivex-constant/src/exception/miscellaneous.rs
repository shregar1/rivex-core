use crate::abstraction::ConstantTrait;

use crate::http::abstraction::HTTPConstantTrait;

pub struct MiscellaneousException;

impl MiscellaneousException {
    pub const ROUTING: &str = "routing_error";
    pub const PARSE: &str = "parse_error";
    pub const SERIALIZATION: &str = "serialization_error";
    pub const DESERIALIZATION: &str = "deserialization_error";
    pub const CONFIG: &str = "config_error";
    pub const IO: &str = "io_error";
    pub const CRYPTO: &str = "crypto_error";
    pub const PROTOCOL: &str = "protocol_error";
}

impl ConstantTrait for MiscellaneousException {
    fn kind(&self) -> &'static str {
        "MiscellaneousException"
    }
}

impl HTTPConstantTrait for MiscellaneousException {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

use super::abstraction::ExceptionConstantTrait;

impl ExceptionConstantTrait for MiscellaneousException {
    fn exception_kind(&self) -> &'static str {
        "misc"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_misc_errors() {
        assert_eq!(MiscellaneousException::ROUTING, "routing_error");
        assert_eq!(MiscellaneousException::PARSE, "parse_error");
        assert_eq!(MiscellaneousException::CRYPTO, "crypto_error");
    }
}
