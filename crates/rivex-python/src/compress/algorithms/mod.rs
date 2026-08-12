//! Compression algorithms module.

pub mod abstraction;
pub mod brotli;
pub mod gzip;
pub mod lz4;
pub mod zstd;

pub use abstraction::CompressionAlgorithmTrait;
pub use brotli::BrotliAlgorithm;
pub use gzip::GzipAlgorithm;
pub use lz4::Lz4Algorithm;
pub use zstd::ZstdAlgorithm;

/// Factory function to load default registered compression algorithm providers.
pub fn default_algorithms() -> Vec<Box<dyn CompressionAlgorithmTrait>> {
    vec![
        Box::new(GzipAlgorithm::new()),
        Box::new(BrotliAlgorithm::new()),
        Box::new(ZstdAlgorithm::new()),
        Box::new(Lz4Algorithm::new()),
    ]
}
