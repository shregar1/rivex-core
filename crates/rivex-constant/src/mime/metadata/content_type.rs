use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct MetadataContentType;

impl MetadataContentType {
    pub const EXIF: &str = "application/exif";
    pub const XMP: &str = "application/rdf+xml";
    pub const IPTC: &str = "application/vnd.iptc.xmp";
    pub const ICC_PROFILE: &str = "application/vnd.iccprofile";
}

impl ConstantTrait for MetadataContentType {
    fn kind(&self) -> &'static str {
        "MetadataContentType"
    }
}


impl MimeConstantTrait for MetadataContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metadata_content_types() {
        assert!(MetadataContentType::EXIF.starts_with("application/"));
    }
}
