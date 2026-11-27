use crate::abstraction::ConstantTrait;

use super::super::abstraction::WebRTCConstantTrait;
use super::abstraction::WebRTCResponseConstantTrait;

pub struct WebRTCResponseEntity;

impl WebRTCResponseEntity {
    pub const OFFER: &str = "offer";
    pub const ANSWER: &str = "answer";
    pub const PRANSWER: &str = "pranswer";
    pub const ROLLBACK: &str = "rollback";
    pub const CANDIDATE: &str = "candidate";
    pub const BYE: &str = "bye";
}

impl ConstantTrait for WebRTCResponseEntity {
    fn kind(&self) -> &'static str {
        "WebRTCResponseEntity"
    }
}

impl WebRTCConstantTrait for WebRTCResponseEntity {
    fn rtc_kind(&self) -> &'static str {
        "response"
    }
}

impl WebRTCResponseConstantTrait for WebRTCResponseEntity {
    fn response_kind(&self) -> &'static str {
        "entity"
    }
}
