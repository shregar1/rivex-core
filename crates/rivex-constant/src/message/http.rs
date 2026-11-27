use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

pub struct HTTPMessage;

impl HTTPMessage {
    pub const INTERNAL: &str = "An internal server error occurred.";
    pub const INVALID_REQUEST: &str = "The request is malformed or invalid.";
    pub const UNAUTHORIZED: &str = "Authentication is required.";
    pub const FORBIDDEN: &str = "Access to this resource is forbidden.";
    pub const NOT_FOUND: &str = "The requested resource was not found.";
    pub const METHOD_NOT_ALLOWED: &str = "The HTTP method is not allowed for this resource.";
    pub const PAYLOAD_TOO_LARGE: &str = "The request body exceeds the maximum allowed size.";
    pub const RATE_LIMITED: &str = "Too many requests. Please try again later.";
    pub const TIMEOUT: &str = "The request timed out.";
    pub const SERVICE_UNAVAILABLE: &str = "The service is temporarily unavailable.";
}

impl ConstantTrait for HTTPMessage {
    fn kind(&self) -> &'static str {
        "HTTPMessage"
    }
}

impl HTTPConstantTrait for HTTPMessage {
    fn http_kind(&self) -> &'static str {
        "message"
    }
}

use super::abstraction::MessageConstantTrait;

impl MessageConstantTrait for HTTPMessage {
    fn message_kind(&self) -> &'static str {
        "http"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_messages_non_empty() {
        assert!(!HTTPMessage::INTERNAL.is_empty());
        assert!(!HTTPMessage::NOT_FOUND.is_empty());
        assert!(!HTTPMessage::RATE_LIMITED.is_empty());
    }
}
