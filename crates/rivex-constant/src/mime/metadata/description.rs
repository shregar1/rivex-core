use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct MetadataDescription;

impl MetadataDescription {
    pub const EXIF: &str = "Exchangeable Image File Format — image metadata standard for cameras and scanners.";
    pub const XMP: &str = "Extensible Metadata Platform — Adobe's XML-based metadata standard.";
    pub const IPTC: &str = "IPTC — metadata standard for news and stock photography.";
    pub const ID3: &str = "ID3 — metadata container most commonly used in MP3 audio files.";
    pub const VORBIS_COMMENTS: &str = "Vorbis Comments — metadata format used by Vorbis, FLAC, and Opus.";
    pub const APE_TAGS: &str = "APE Tags — flexible audio metadata format used in Monkey's Audio and other formats.";
    pub const ICC_PROFILE: &str = "ICC Color Profile — standardized color management data.";
}

impl ConstantTrait for MetadataDescription {
    fn kind(&self) -> &'static str {
        "MetadataDescription"
    }
}


impl MimeConstantTrait for MetadataDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!MetadataDescription::EXIF.is_empty());
        assert!(!MetadataDescription::ID3.is_empty());
    }
}
