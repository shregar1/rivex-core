use crate::abstraction::ConstantTrait;

use super::super::abstraction::WebRTCConstantTrait;
use super::abstraction::WebRTCStatusConstantTrait;

pub struct WebRTCStatusLabel;

impl WebRTCStatusLabel {
    pub const REASON_SWITCHING_PROTOCOLS: &str = "Switching Protocols";
    pub const REASON_OK: &str = "OK";
    pub const REASON_BAD_REQUEST: &str = "Bad Request";
    pub const REASON_UNAUTHORIZED: &str = "Unauthorized";
    pub const REASON_FORBIDDEN: &str = "Forbidden";
    pub const REASON_NOT_FOUND: &str = "Not Found";
    pub const REASON_METHOD_NOT_ALLOWED: &str = "Method Not Allowed";
    pub const REASON_UNSUPPORTED_MEDIA_TYPE: &str = "Unsupported Media Type";
    pub const REASON_INTERNAL_SERVER_ERROR: &str = "Internal Server Error";
    pub const REASON_SERVICE_UNAVAILABLE: &str = "Service Unavailable";
}

impl ConstantTrait for WebRTCStatusLabel {
    fn kind(&self) -> &'static str {
        "WebRTCStatusLabel"
    }
}

impl WebRTCConstantTrait for WebRTCStatusLabel {
    fn rtc_kind(&self) -> &'static str {
        "status"
    }
}

impl WebRTCStatusConstantTrait for WebRTCStatusLabel {
    fn status_kind(&self) -> &'static str {
        "label"
    }
}
