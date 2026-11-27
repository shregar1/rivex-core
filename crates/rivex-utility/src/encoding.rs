//! HTTP content-encoding utility (gzip).

use std::io::{Read, Write};

use bytes::Bytes;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;

use crate::abstraction::UtilityTrait;

/// HTTP content-encoding helpers (gzip).
pub struct Encoding;

impl Encoding {
    /// Gzip-compress `data` at the "fast" compression level.
    pub fn gzip_encode(data: &[u8]) -> Result<Bytes, std::io::Error> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
        encoder.write_all(data)?;
        let compressed = encoder.finish()?;
        Ok(Bytes::from(compressed))
    }

    /// Gzip-decompress `data`.
    pub fn gzip_decode(data: &[u8]) -> Result<Bytes, std::io::Error> {
        let mut decoder = GzDecoder::new(data);
        let mut decompressed = Vec::new();
        decoder.read_to_end(&mut decompressed)?;
        Ok(Bytes::from(decompressed))
    }
}

impl UtilityTrait for Encoding {
    fn utility_kind(&self) -> &'static str {
        "encoding"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let original = b"hello world, this is a test of gzip compression";
        let compressed = Encoding::gzip_encode(original).unwrap();
        let decompressed = Encoding::gzip_decode(&compressed).unwrap();
        assert_eq!(&decompressed[..], &original[..]);
    }

    #[test]
    fn compresses_data() {
        // Highly compressible input.
        let original = vec![b'A'; 1024];
        let compressed = Encoding::gzip_encode(&original).unwrap();
        assert!(
            compressed.len() < original.len(),
            "expected compression to shrink input ({} -> {})",
            original.len(),
            compressed.len()
        );
    }

    #[test]
    fn utility_kind() {
        assert_eq!(Encoding.utility_kind(), "encoding");
    }
}
