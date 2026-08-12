//! Compression utilities -- Gzip, Brotli, Zstd, LZ4.

pub mod abstraction;
pub mod algorithms;
pub mod brotli;
pub mod gzip;
pub mod lz4;
pub mod zstd;

#[allow(unused_imports)]
pub use abstraction::CompressionEngine;
pub use brotli::Brotli;
pub use gzip::Gzip;
pub use lz4::Lz4;
pub use zstd::Zstd;

use pyo3::prelude::*;

/// Register all compression classes onto the parent PyModule.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Gzip>()?;
    m.add_class::<Brotli>()?;
    m.add_class::<Zstd>()?;
    m.add_class::<Lz4>()?;
    Ok(())
}
