use crate::abstraction::ConstantTrait;

use super::super::abstraction::QuicConstantTrait;
use super::abstraction::QuicRequestConstantTrait;

pub struct QuicRequestHeader;

impl QuicRequestHeader {
    pub const METHOD: &str = ":method";
    pub const PATH: &str = ":path";
    pub const SCHEME: &str = ":scheme";
    pub const AUTHORITY: &str = ":authority";
    pub const CONTENT_TYPE: &str = "content-type";
    pub const USER_AGENT: &str = "user-agent";
}

impl ConstantTrait for QuicRequestHeader {
    fn kind(&self) -> &'static str {
        "QuicRequestHeader"
    }
}

impl QuicConstantTrait for QuicRequestHeader {
    fn quic_kind(&self) -> &'static str {
        "request"
    }
}

impl QuicRequestConstantTrait for QuicRequestHeader {
    fn request_kind(&self) -> &'static str {
        "header"
    }
}
