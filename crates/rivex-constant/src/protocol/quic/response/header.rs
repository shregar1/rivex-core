use crate::abstraction::ConstantTrait;

use super::super::abstraction::QuicConstantTrait;
use super::abstraction::QuicResponseConstantTrait;

pub struct QuicResponseHeader;

impl QuicResponseHeader {
    pub const STATUS: &str = ":status";
    pub const CONTENT_TYPE: &str = "content-type";
    pub const SERVER: &str = "server";
    pub const DATE: &str = "date";
    pub const ALT_SVC: &str = "alt-svc";
}

impl ConstantTrait for QuicResponseHeader {
    fn kind(&self) -> &'static str {
        "QuicResponseHeader"
    }
}

impl QuicConstantTrait for QuicResponseHeader {
    fn quic_kind(&self) -> &'static str {
        "response"
    }
}

impl QuicResponseConstantTrait for QuicResponseHeader {
    fn response_kind(&self) -> &'static str {
        "header"
    }
}
