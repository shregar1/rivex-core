use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::MiscellaneousExceptionConstantTrait;
use super::super::abstraction::ExceptionConstantTrait;

pub struct MiscellaneousExceptionLabel;

impl MiscellaneousExceptionLabel {
    pub const ROUTING: &str = "Routing Error";
    pub const PARSE: &str = "Parse Error";
    pub const SERIALIZATION: &str = "Serialization Error";
    pub const DESERIALIZATION: &str = "Deserialization Error";
    pub const CONFIG: &str = "Configuration Error";
    pub const IO: &str = "I/O Error";
    pub const CRYPTO: &str = "Crypto Error";
    pub const PROTOCOL: &str = "Protocol Error";
}

impl ConstantTrait for MiscellaneousExceptionLabel {
    fn kind(&self) -> &'static str {
        "MiscellaneousExceptionLabel"
    }
}

impl HTTPConstantTrait for MiscellaneousExceptionLabel {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for MiscellaneousExceptionLabel {
    fn exception_kind(&self) -> &'static str {
        "misc"
    }
}

impl MiscellaneousExceptionConstantTrait for MiscellaneousExceptionLabel {
    fn misc_exception_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_misc_labels() {
        assert_eq!(MiscellaneousExceptionLabel::ROUTING, "Routing Error");
        assert_eq!(MiscellaneousExceptionLabel::CRYPTO, "Crypto Error");
    }
}
