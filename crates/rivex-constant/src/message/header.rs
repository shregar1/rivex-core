use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

pub struct HeaderMessage;

impl HeaderMessage {
    pub const ERROR_CODE: &str = "The HTTP header that carries the machine-readable error code.";
    pub const REQUEST_ID: &str = "The HTTP header that carries the request ID for tracing.";
}

impl ConstantTrait for HeaderMessage {
    fn kind(&self) -> &'static str {
        "HeaderMessage"
    }
}

impl HTTPConstantTrait for HeaderMessage {
    fn http_kind(&self) -> &'static str {
        "message"
    }
}

use super::abstraction::MessageConstantTrait;

impl MessageConstantTrait for HeaderMessage {
    fn message_kind(&self) -> &'static str {
        "header"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_messages_non_empty() {
        assert!(!HeaderMessage::ERROR_CODE.is_empty());
        assert!(!HeaderMessage::REQUEST_ID.is_empty());
    }
}
