use crate::abstraction::ConstantTrait;

use super::super::abstraction::QuicConstantTrait;
use super::abstraction::QuicResponseConstantTrait;

pub struct QuicResponseEntity;

impl QuicResponseEntity {
    pub const STREAM: &str = "stream";
    pub const DATAGRAM: &str = "datagram";
    pub const HANDSHAKE_DONE: &str = "handshake-done";
}

impl ConstantTrait for QuicResponseEntity {
    fn kind(&self) -> &'static str {
        "QuicResponseEntity"
    }
}

impl QuicConstantTrait for QuicResponseEntity {
    fn quic_kind(&self) -> &'static str {
        "response"
    }
}

impl QuicResponseConstantTrait for QuicResponseEntity {
    fn response_kind(&self) -> &'static str {
        "entity"
    }
}
