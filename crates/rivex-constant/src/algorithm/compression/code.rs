use crate::abstraction::ConstantTrait;

use super::super::abstraction::AlgorithmConstantTrait;
use super::abstraction::CompressionConstantTrait;

pub struct CompressionCode;

impl CompressionCode {
    pub const NONE: u8 = 0;
    pub const GZIP: u8 = 1;
    pub const DEFLATE: u8 = 2;
    pub const BROTLI: u8 = 3;
    pub const ZSTD: u8 = 4;
    pub const LZ4: u8 = 5;
    pub const SNAPPY: u8 = 6;
    pub const LZMA: u8 = 7;
    pub const XZ: u8 = 8;
    pub const BZIP2: u8 = 9;
    pub const ZLIB: u8 = 10;
}

impl ConstantTrait for CompressionCode {
    fn kind(&self) -> &'static str {
        "CompressionCode"
    }
}

impl AlgorithmConstantTrait for CompressionCode {
    fn algo_kind(&self) -> &'static str {
        "compression"
    }
}

impl CompressionConstantTrait for CompressionCode {
    fn compression_kind(&self) -> &'static str {
        "code"
    }
}
