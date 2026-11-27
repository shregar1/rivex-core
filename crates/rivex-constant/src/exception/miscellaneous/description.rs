use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::MiscellaneousExceptionConstantTrait;
use super::super::abstraction::ExceptionConstantTrait;

pub struct MiscellaneousExceptionDescription;

impl MiscellaneousExceptionDescription {
    pub const ROUTING: &str =
        "The URL could not be matched to a registered handler or failed internal route resolution.";
    pub const PARSE: &str =
        "A parser failed to transform the input into the expected structured form.";
    pub const SERIALIZATION: &str =
        "A value could not be converted to its serialized representation.";
    pub const DESERIALIZATION: &str =
        "A serialized payload could not be converted back to its in-memory representation.";
    pub const CONFIG: &str =
        "A configuration value is missing, malformed, or otherwise invalid.";
    pub const IO: &str =
        "A low-level I/O operation (file, socket, pipe) failed.";
    pub const CRYPTO: &str =
        "A cryptographic primitive (hash, signature, cipher) failed or returned an invalid result.";
    pub const PROTOCOL: &str =
        "A generic protocol exception indicating a failure in the protocol exchange.";
}

impl ConstantTrait for MiscellaneousExceptionDescription {
    fn kind(&self) -> &'static str {
        "MiscellaneousExceptionDescription"
    }
}

impl HTTPConstantTrait for MiscellaneousExceptionDescription {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for MiscellaneousExceptionDescription {
    fn exception_kind(&self) -> &'static str {
        "misc"
    }
}

impl MiscellaneousExceptionConstantTrait for MiscellaneousExceptionDescription {
    fn misc_exception_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_misc_descriptions() {
        assert!(!MiscellaneousExceptionDescription::ROUTING.is_empty());
        assert!(!MiscellaneousExceptionDescription::CRYPTO.is_empty());
    }
}
