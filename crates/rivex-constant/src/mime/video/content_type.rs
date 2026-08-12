use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct VideoContentType;

impl VideoContentType {
    pub const MP4: &str = "video/mp4";
    pub const OGG: &str = "video/ogg";
    pub const WEBM: &str = "video/webm";
    pub const AVI: &str = "video/x-msvideo";
    pub const QUICKTIME: &str = "video/quicktime";
    pub const MATROSKA: &str = "video/x-matroska";
}

impl ConstantTrait for VideoContentType {
    fn kind(&self) -> &'static str {
        "VideoContentType"
    }
}


impl MimeConstantTrait for VideoContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_video_content_types() {
        assert!(VideoContentType::MP4.starts_with("video/"));
        assert!(VideoContentType::WEBM.starts_with("video/"));
    }
}
