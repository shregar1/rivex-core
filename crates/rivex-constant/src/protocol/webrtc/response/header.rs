use crate::abstraction::ConstantTrait;

use super::super::abstraction::WebRTCConstantTrait;
use super::abstraction::WebRTCResponseConstantTrait;

pub struct WebRTCResponseHeader;

impl WebRTCResponseHeader {
    pub const CONTENT_TYPE: &str = "content-type";
    pub const ACCESS_CONTROL_ALLOW_ORIGIN: &str = "access-control-allow-origin";
    pub const ACCESS_CONTROL_ALLOW_CREDENTIALS: &str = "access-control-allow-credentials";
}

impl ConstantTrait for WebRTCResponseHeader {
    fn kind(&self) -> &'static str {
        "WebRTCResponseHeader"
    }
}

impl WebRTCConstantTrait for WebRTCResponseHeader {
    fn rtc_kind(&self) -> &'static str {
        "response"
    }
}

impl WebRTCResponseConstantTrait for WebRTCResponseHeader {
    fn response_kind(&self) -> &'static str {
        "header"
    }
}
