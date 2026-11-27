use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::MiscellaneousExceptionConstantTrait;
use super::super::abstraction::ExceptionConstantTrait;

pub struct MiscellaneousExceptionMessage;

impl MiscellaneousExceptionMessage {
    pub const ROUTING: &str = "A routing exception occurred.";
    pub const PARSE: &str = "The input could not be parsed.";
    pub const SERIALIZATION: &str = "A value could not be serialized.";
    pub const DESERIALIZATION: &str = "A value could not be deserialized.";
    pub const CONFIG: &str = "The configuration is invalid.";
    pub const IO: &str = "An I/O exception occurred.";
    pub const CRYPTO: &str = "A cryptographic operation failed.";
    pub const PROTOCOL: &str = "A protocol exception occurred.";
}

impl ConstantTrait for MiscellaneousExceptionMessage {
    fn kind(&self) -> &'static str {
        "MiscellaneousExceptionMessage"
    }
}

impl HTTPConstantTrait for MiscellaneousExceptionMessage {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for MiscellaneousExceptionMessage {
    fn exception_kind(&self) -> &'static str {
        "misc"
    }
}

impl MiscellaneousExceptionConstantTrait for MiscellaneousExceptionMessage {
    fn misc_exception_kind(&self) -> &'static str {
        "message"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_misc_messages() {
        assert!(!MiscellaneousExceptionMessage::ROUTING.is_empty());
        assert!(!MiscellaneousExceptionMessage::CRYPTO.is_empty());
    }
}
