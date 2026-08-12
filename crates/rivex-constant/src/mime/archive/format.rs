use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct ArchiveFormat;

impl ArchiveFormat {
    pub const ZIP: &str = "zip";
    pub const ZIPX: &str = "zipx";
    pub const TAR: &str = "tar";
    pub const GZIP: &str = "gzip";
    pub const BZIP2: &str = "bzip2";
    pub const XZ: &str = "xz";
    pub const ZSTANDARD: &str = "zstd";
    pub const SEVEN_ZIP: &str = "7z";
    pub const RAR: &str = "rar";
    pub const LZMA: &str = "lzma";
    pub const LZIP: &str = "lzip";
    pub const CAB: &str = "cab";
    pub const ARJ: &str = "arj";
    pub const ACE: &str = "ace";
    pub const CPIO: &str = "cpio";
    pub const Z: &str = "compress";
    pub const ISO: &str = "iso";
    pub const DMG: &str = "dmg";
    pub const IMG: &str = "img";
}

impl ConstantTrait for ArchiveFormat {
    fn kind(&self) -> &'static str {
        "ArchiveFormat"
    }
}


impl MimeConstantTrait for ArchiveFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_archive_formats() {
        assert_eq!(ArchiveFormat::ZIP, "zip");
        assert_eq!(ArchiveFormat::TAR, "tar");
        assert_eq!(ArchiveFormat::GZIP, "gzip");
    }
}
