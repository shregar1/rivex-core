use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

pub struct MiscellaneousMessage;

impl MiscellaneousMessage {
    pub const ROUTING: &str = "A routing error occurred.";
    pub const PARSE: &str = "The input could not be parsed.";
    pub const SERIALIZATION: &str = "A value could not be serialized.";
    pub const DESERIALIZATION: &str = "A value could not be deserialized.";
    pub const CONFIG: &str = "The configuration is invalid.";
    pub const IO: &str = "An I/O error occurred.";
    pub const CRYPTO: &str = "A cryptographic operation failed.";
    pub const PROTOCOL: &str = "A protocol error occurred.";
}

impl ConstantTrait for MiscellaneousMessage {
    fn kind(&self) -> &'static str {
        "MiscellaneousMessage"
    }
}

impl HTTPConstantTrait for MiscellaneousMessage {
    fn http_kind(&self) -> &'static str {
        "message"
    }
}

use super::abstraction::MessageConstantTrait;

impl MessageConstantTrait for MiscellaneousMessage {
    fn message_kind(&self) -> &'static str {
        "misc"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_misc_messages() {
        assert!(!MiscellaneousMessage::ROUTING.is_empty());
        assert!(!MiscellaneousMessage::CRYPTO.is_empty());
    }
}
