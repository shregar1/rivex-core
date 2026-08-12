use crate::abstraction::ConstantTrait;

use super::super::abstraction::AlgorithmConstantTrait;
use super::abstraction::EncodingConstantTrait;

pub struct EncodingCode;

impl EncodingCode {
    pub const BASE64: u8 = 0;
    pub const BASE64_URL: u8 = 1;
    pub const BASE32: u8 = 2;
    pub const BASE16_HEX: u8 = 3;
    pub const URL_PERCENT: u8 = 4;
    pub const HTML_ENTITY: u8 = 5;
    pub const JSON_ESCAPE: u8 = 6;
    pub const UTF8: u8 = 7;
    pub const UTF16: u8 = 8;
    pub const ASCII: u8 = 9;
    pub const QUOTED_PRINTABLE: u8 = 10;
}

impl ConstantTrait for EncodingCode {
    fn kind(&self) -> &'static str {
        "EncodingCode"
    }
}

impl AlgorithmConstantTrait for EncodingCode {
    fn algo_kind(&self) -> &'static str {
        "encoding"
    }
}

impl EncodingConstantTrait for EncodingCode {
    fn encoding_kind(&self) -> &'static str {
        "code"
    }
}
