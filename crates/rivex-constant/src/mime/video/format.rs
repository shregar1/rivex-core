use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct VideoFormat;

impl VideoFormat {
    pub const MP4: &str = "mp4";
    pub const OGG: &str = "ogg";
    pub const WEBM: &str = "webm";
    pub const AVI: &str = "x-msvideo";
    pub const QUICKTIME: &str = "quicktime";
    pub const MATROSKA: &str = "x-matroska";
}

impl ConstantTrait for VideoFormat {
    fn kind(&self) -> &'static str {
        "VideoFormat"
    }
}


impl MimeConstantTrait for VideoFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_video_formats() {
        assert_eq!(VideoFormat::MP4, "mp4");
        assert_eq!(VideoFormat::WEBM, "webm");
    }
}
