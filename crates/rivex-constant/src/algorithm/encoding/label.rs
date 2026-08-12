use crate::abstraction::ConstantTrait;

use super::super::abstraction::AlgorithmConstantTrait;
use super::abstraction::EncodingConstantTrait;

pub struct EncodingLabel;

impl EncodingLabel {
    pub const BASE64: &str = "Base64";
    pub const BASE64_URL: &str = "Base64-URL";
    pub const BASE32: &str = "Base32";
    pub const BASE16_HEX: &str = "Base16 (Hex)";
    pub const URL_PERCENT: &str = "URL Percent-encoding";
    pub const HTML_ENTITY: &str = "HTML Entity";
    pub const JSON_ESCAPE: &str = "JSON Escape";
    pub const UTF8: &str = "UTF-8";
    pub const UTF16: &str = "UTF-16";
    pub const ASCII: &str = "ASCII";
    pub const QUOTED_PRINTABLE: &str = "Quoted-Printable";
}

impl ConstantTrait for EncodingLabel {
    fn kind(&self) -> &'static str {
        "EncodingLabel"
    }
}

impl AlgorithmConstantTrait for EncodingLabel {
    fn algo_kind(&self) -> &'static str {
        "encoding"
    }
}

impl EncodingConstantTrait for EncodingLabel {
    fn encoding_kind(&self) -> &'static str {
        "label"
    }
}
