use crate::abstraction::ConstantTrait;

use super::abstraction::WebRTCConstantTrait;

pub struct WebRTCMethod;

impl WebRTCMethod {
    pub const POST: &str = "POST";
    pub const OPTIONS: &str = "OPTIONS";
}

impl ConstantTrait for WebRTCMethod {
    fn kind(&self) -> &'static str {
        "WebRTCMethod"
    }
}

impl WebRTCConstantTrait for WebRTCMethod {
    fn rtc_kind(&self) -> &'static str {
        "method"
    }
}
