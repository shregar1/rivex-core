use crate::abstraction::ConstantTrait;

use super::super::abstraction::WebRTCConstantTrait;
use super::abstraction::WebRTCRequestConstantTrait;

pub struct WebRTCRequestEntity;

impl WebRTCRequestEntity {
    pub const OFFER: &str = "offer";
    pub const ANSWER: &str = "answer";
    pub const PRANSWER: &str = "pranswer";
    pub const ROLLBACK: &str = "rollback";
    pub const CANDIDATE: &str = "candidate";
    pub const BYE: &str = "bye";
}

impl ConstantTrait for WebRTCRequestEntity {
    fn kind(&self) -> &'static str {
        "WebRTCRequestEntity"
    }
}

impl WebRTCConstantTrait for WebRTCRequestEntity {
    fn rtc_kind(&self) -> &'static str {
        "request"
    }
}

impl WebRTCRequestConstantTrait for WebRTCRequestEntity {
    fn request_kind(&self) -> &'static str {
        "entity"
    }
}
