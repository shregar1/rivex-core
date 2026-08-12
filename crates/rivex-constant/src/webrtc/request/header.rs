use crate::abstraction::ConstantTrait;

use super::super::abstraction::WebRTCConstantTrait;
use super::abstraction::WebRTCRequestConstantTrait;

pub struct WebRTCRequestHeader;

impl WebRTCRequestHeader {
    pub const CONTENT_TYPE: &str = "content-type";
    pub const AUTHORIZATION: &str = "authorization";
    pub const ORIGIN: &str = "origin";
}

impl ConstantTrait for WebRTCRequestHeader {
    fn kind(&self) -> &'static str {
        "WebRTCRequestHeader"
    }
}

impl WebRTCConstantTrait for WebRTCRequestHeader {
    fn rtc_kind(&self) -> &'static str {
        "request"
    }
}

impl WebRTCRequestConstantTrait for WebRTCRequestHeader {
    fn request_kind(&self) -> &'static str {
        "header"
    }
}
