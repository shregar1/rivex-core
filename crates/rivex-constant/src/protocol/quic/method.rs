use crate::abstraction::ConstantTrait;

use super::abstraction::QuicConstantTrait;

pub struct QuicMethod;

impl QuicMethod {
    pub const CONNECT: &str = "CONNECT";
}

impl ConstantTrait for QuicMethod {
    fn kind(&self) -> &'static str {
        "QuicMethod"
    }
}

impl QuicConstantTrait for QuicMethod {
    fn quic_kind(&self) -> &'static str {
        "method"
    }
}
