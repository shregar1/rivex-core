use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct ArchiveContentType;

impl ArchiveContentType {
    pub const ZIP: &str = "application/zip";
    pub const TAR: &str = "application/x-tar";
    pub const GZIP: &str = "application/gzip";
    pub const BZIP2: &str = "application/x-bzip2";
    pub const XZ: &str = "application/x-xz";
    pub const ZSTANDARD: &str = "application/zstd";
    pub const SEVEN_ZIP: &str = "application/x-7z-compressed";
    pub const RAR: &str = "application/vnd.rar";
    pub const LZIP: &str = "application/lzip";
    pub const CAB: &str = "application/vnd.ms-cab-compressed";
    pub const CPIO: &str = "application/x-cpio";
    pub const Z: &str = "application/x-compress";
    pub const ISO: &str = "application/x-iso9660-image";
    pub const DMG: &str = "application/x-apple-diskimage";
}

impl ConstantTrait for ArchiveContentType {
    fn kind(&self) -> &'static str {
        "ArchiveContentType"
    }
}


impl MimeConstantTrait for ArchiveContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_archive_content_types() {
        assert!(ArchiveContentType::ZIP.starts_with("application/"));
        assert!(ArchiveContentType::TAR.starts_with("application/"));
    }
}
