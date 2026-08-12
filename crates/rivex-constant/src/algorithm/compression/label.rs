use crate::abstraction::ConstantTrait;

use super::super::abstraction::AlgorithmConstantTrait;
use super::abstraction::CompressionConstantTrait;

pub struct CompressionLabel;

impl CompressionLabel {
    pub const NONE: &str = "none";
    pub const GZIP: &str = "gzip";
    pub const DEFLATE: &str = "deflate";
    pub const BROTLI: &str = "br";
    pub const ZSTD: &str = "zstd";
    pub const LZ4: &str = "lz4";
    pub const SNAPPY: &str = "snappy";
    pub const LZMA: &str = "lzma";
    pub const XZ: &str = "xz";
    pub const BZIP2: &str = "bzip2";
    pub const ZLIB: &str = "zlib";
}

impl ConstantTrait for CompressionLabel {
    fn kind(&self) -> &'static str {
        "CompressionLabel"
    }
}

impl AlgorithmConstantTrait for CompressionLabel {
    fn algo_kind(&self) -> &'static str {
        "compression"
    }
}

impl CompressionConstantTrait for CompressionLabel {
    fn compression_kind(&self) -> &'static str {
        "label"
    }
}
