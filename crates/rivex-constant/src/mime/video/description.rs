use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct VideoDescription;

impl VideoDescription {
    pub const MP4: &str =
        "MPEG-4 Part 14 — the dominant container for streaming video on the web.";
    pub const OGG: &str =
        "Ogg Theora — open video container, royalty-free.";
    pub const WEBM: &str =
        "WebM — royalty-free open container based on Matroska, used widely for HTML5 video.";
    pub const AVI: &str =
        "Audio Video Interleave — legacy Microsoft container format.";
    pub const QUICKTIME: &str =
        "QuickTime File Format — Apple's container format, used with the .mov extension.";
    pub const MATROSKA: &str =
        "Matroska — open container often used for high-definition video.";
}

impl ConstantTrait for VideoDescription {
    fn kind(&self) -> &'static str {
        "VideoDescription"
    }
}


impl MimeConstantTrait for VideoDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!VideoDescription::MP4.is_empty());
        assert!(!VideoDescription::WEBM.is_empty());
    }
}
