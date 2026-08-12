use crate::abstraction::ConstantTrait;

use super::super::abstraction::AlgorithmConstantTrait;
use super::abstraction::CompressionConstantTrait;

pub struct CompressionDescription;

impl CompressionDescription {
    pub const NONE: &str =
        "No compression applied — bytes are transmitted verbatim.";
    pub const GZIP: &str =
        "gzip — DEFLATE wrapped with a small header and trailer; ubiquitous on the web.";
    pub const DEFLATE: &str =
        "DEFLATE — combination of LZ77 and Huffman coding used inside gzip, zlib, and ZIP.";
    pub const BROTLI: &str =
        "Brotli — modern compression by Google offering significantly better ratios than gzip at slightly higher CPU cost.";
    pub const ZSTD: &str =
        "Zstandard — fast real-time compression with ratios comparable to or better than deflate.";
    pub const LZ4: &str =
        "LZ4 — extremely fast compression optimized for low-latency scenarios; used in storage engines.";
    pub const SNAPPY: &str =
        "Snappy — Google's fast compression format used in Bigtable, Cassandra, and other data stores.";
    pub const LZMA: &str =
        "LZMA — high-ratio compression used in 7-Zip and XZ; slow but excellent density.";
    pub const XZ: &str =
        "XZ — LZMA-based format with header checks; the de facto standard for compressing Linux distributions.";
    pub const BZIP2: &str =
        "BZip2 — Burrows–Wheeler-transform-based compression often used for source tarballs.";
    pub const ZLIB: &str =
        "zlib — DEFLATE wrapper with a small header and Adler-32 checksum; used in many network protocols.";
}

impl ConstantTrait for CompressionDescription {
    fn kind(&self) -> &'static str {
        "CompressionDescription"
    }
}

impl AlgorithmConstantTrait for CompressionDescription {
    fn algo_kind(&self) -> &'static str {
        "compression"
    }
}

impl CompressionConstantTrait for CompressionDescription {
    fn compression_kind(&self) -> &'static str {
        "description"
    }
}
