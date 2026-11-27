use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::HTTPConstantTrait;
use super::abstraction::RequestStatusConstantTrait;
use super::super::abstraction::RequestConstantTrait;

pub struct RequestStatusDescription;

impl RequestStatusDescription {
    pub const CONTINUE: &str =
        "The server has received the request headers and the client should proceed to send the request body.";
    pub const SWITCHING_PROTOCOLS: &str =
        "The requester has asked the server to switch protocols and the server has agreed to do so.";
    pub const PROCESSING: &str =
        "The server has received and is processing the request, but no response is available yet.";
    pub const EARLY_HINTS: &str =
        "The server is sending preliminary headers before the final response so the client can begin preloading resources.";
}

impl ConstantTrait for RequestStatusDescription {
    fn kind(&self) -> &'static str {
        "RequestStatusDescription"
    }
}

impl HTTPConstantTrait for RequestStatusDescription {
    fn http_kind(&self) -> &'static str {
        "status"
    }
}

impl RequestConstantTrait for RequestStatusDescription {
    fn request_kind(&self) -> &'static str {
        "status"
    }
}

impl RequestStatusConstantTrait for RequestStatusDescription {
    fn status_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!RequestStatusDescription::CONTINUE.is_empty());
        assert!(!RequestStatusDescription::SWITCHING_PROTOCOLS.is_empty());
        assert!(!RequestStatusDescription::PROCESSING.is_empty());
        assert!(!RequestStatusDescription::EARLY_HINTS.is_empty());
    }
}
