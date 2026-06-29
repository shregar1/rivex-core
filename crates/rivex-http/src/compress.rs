use bytes::Bytes;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::io::{Read, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Gzip,
    Identity,
}

impl Encoding {
    pub fn from_accept(accept_encoding: &str) -> Self {
        if accept_encoding.contains("gzip") {
            Self::Gzip
        } else {
            Self::Identity
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Gzip => "gzip",
            Self::Identity => "identity",
        }
    }
}

pub fn gzip_encode(data: &[u8]) -> Result<Bytes, std::io::Error> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(data)?;
    let compressed = encoder.finish()?;
    Ok(Bytes::from(compressed))
}

pub fn gzip_decode(data: &[u8]) -> Result<Bytes, std::io::Error> {
    let mut decoder = GzDecoder::new(data);
    let mut decompressed = Vec::new();
    decoder.read_to_end(&mut decompressed)?;
    Ok(Bytes::from(decompressed))
}

pub fn should_compress(content_type: &str, body_len: usize) -> bool {
    if body_len < 256 {
        return false;
    }
    let compressible = [
        "text/",
        "application/json",
        "application/xml",
        "application/javascript",
        "image/svg+xml",
    ];
    compressible
        .iter()
        .any(|prefix| content_type.starts_with(prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encoding_from_accept_gzip() {
        let enc = Encoding::from_accept("gzip, deflate");
        assert_eq!(enc, Encoding::Gzip);
    }

    #[test]
    fn test_encoding_from_accept_none() {
        let enc = Encoding::from_accept("deflate");
        assert_eq!(enc, Encoding::Identity);
    }

    #[test]
    fn test_encoding_as_str() {
        assert_eq!(Encoding::Gzip.as_str(), "gzip");
        assert_eq!(Encoding::Identity.as_str(), "identity");
    }

    #[test]
    fn test_gzip_roundtrip() {
        let original = b"Hello, this is a test of gzip compression roundtrip!";
        let compressed = gzip_encode(original).expect("encode failed");
        let decompressed = gzip_decode(&compressed).expect("decode failed");
        assert_eq!(decompressed.as_ref(), original);
    }

    #[test]
    fn test_gzip_encode_empty() {
        let compressed = gzip_encode(b"").expect("encode empty failed");
        let decompressed = gzip_decode(&compressed).expect("decode empty failed");
        assert!(decompressed.is_empty());
    }

    #[test]
    fn test_should_compress_json() {
        assert!(should_compress("application/json", 1000));
    }

    #[test]
    fn test_should_compress_text() {
        assert!(should_compress("text/html", 500));
    }

    #[test]
    fn test_should_not_compress_small() {
        assert!(!should_compress("application/json", 100));
    }

    #[test]
    fn test_should_not_compress_image() {
        assert!(!should_compress("image/png", 5000));
    }
}
