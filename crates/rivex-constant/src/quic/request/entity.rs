use crate::abstraction::ConstantTrait;

use super::super::abstraction::QuicConstantTrait;
use super::abstraction::QuicRequestConstantTrait;

pub struct QuicRequestEntity;

impl QuicRequestEntity {
    pub const STREAM: &str = "stream";
    pub const DATAGRAM: &str = "datagram";
    pub const INITIAL: &str = "initial";
    pub const HANDSHAKE: &str = "handshake";
}

impl ConstantTrait for QuicRequestEntity {
    fn kind(&self) -> &'static str {
        "QuicRequestEntity"
    }
}

impl QuicConstantTrait for QuicRequestEntity {
    fn quic_kind(&self) -> &'static str {
        "request"
    }
}

impl QuicRequestConstantTrait for QuicRequestEntity {
    fn request_kind(&self) -> &'static str {
        "entity"
    }
}
