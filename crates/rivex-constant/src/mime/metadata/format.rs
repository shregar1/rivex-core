use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct MetadataFormat;

impl MetadataFormat {
    pub const EXIF: &str = "exif";
    pub const XMP: &str = "xmp";
    pub const IPTC: &str = "iptc";
    pub const ID3: &str = "id3";
    pub const VORBIS_COMMENTS: &str = "vorbis-comments";
    pub const APE_TAGS: &str = "ape";
    pub const ICC_PROFILE: &str = "icc-profile";
}

impl ConstantTrait for MetadataFormat {
    fn kind(&self) -> &'static str {
        "MetadataFormat"
    }
}


impl MimeConstantTrait for MetadataFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metadata_formats() {
        assert_eq!(MetadataFormat::EXIF, "exif");
        assert_eq!(MetadataFormat::ID3, "id3");
    }
}
