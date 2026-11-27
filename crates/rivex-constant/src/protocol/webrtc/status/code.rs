use crate::abstraction::ConstantTrait;

use super::super::abstraction::WebRTCConstantTrait;
use super::abstraction::WebRTCStatusConstantTrait;

pub struct WebRTCStatusCode;

impl WebRTCStatusCode {
    pub const SWITCHING_PROTOCOLS: u16 = 101;
    pub const OK: u16 = 200;
    pub const BAD_REQUEST: u16 = 400;
    pub const UNAUTHORIZED: u16 = 401;
    pub const FORBIDDEN: u16 = 403;
    pub const NOT_FOUND: u16 = 404;
    pub const METHOD_NOT_ALLOWED: u16 = 405;
    pub const UNSUPPORTED_MEDIA_TYPE: u16 = 415;
    pub const INTERNAL_SERVER_ERROR: u16 = 500;
    pub const SERVICE_UNAVAILABLE: u16 = 503;
}

impl ConstantTrait for WebRTCStatusCode {
    fn kind(&self) -> &'static str {
        "WebRTCStatusCode"
    }
}

impl WebRTCConstantTrait for WebRTCStatusCode {
    fn rtc_kind(&self) -> &'static str {
        "status"
    }
}

impl WebRTCStatusConstantTrait for WebRTCStatusCode {
    fn status_kind(&self) -> &'static str {
        "code"
    }
}
