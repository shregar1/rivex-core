use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct ArchiveDescription;

impl ArchiveDescription {
    pub const ZIP: &str = "ZIP — popular archive format that supports lossless compression of multiple files.";
    pub const TAR: &str = "TAR — tape archive that bundles multiple files into a single stream without compression.";
    pub const GZIP: &str = "Gzip — GNU zip compression format widely used on the web for compressing responses.";
    pub const BZIP2: &str = "Bzip2 — Burrows–Wheeler-based compression that often yields better ratios than gzip.";
    pub const XZ: &str = "XZ — LZMA-based compression offering high ratios at the cost of memory and CPU.";
    pub const ZSTANDARD: &str = "Zstandard — fast real-time compression with a tunable ratio.";
    pub const SEVEN_ZIP: &str = "7-Zip — high-ratio open archive format developed by Igor Pavlov.";
    pub const RAR: &str = "RAR — proprietary Roshal Archive commonly used for distributing large file collections.";
    pub const LZIP: &str = "LZIP — LZMA-based archive format with safe recovery records.";
    pub const CAB: &str = "CAB — Microsoft Cabinet format used for Windows installation packages.";
    pub const CPIO: &str = "CPIO — classic Unix archive format, ancestor of TAR.";
    pub const ISO: &str = "ISO — optical disc image format based on ISO 9660.";
    pub const DMG: &str = "DMG — Apple Disk Image, a macOS-native compressed mountable archive.";
}

impl ConstantTrait for ArchiveDescription {
    fn kind(&self) -> &'static str {
        "ArchiveDescription"
    }
}


impl MimeConstantTrait for ArchiveDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!ArchiveDescription::ZIP.is_empty());
        assert!(!ArchiveDescription::GZIP.is_empty());
    }
}
