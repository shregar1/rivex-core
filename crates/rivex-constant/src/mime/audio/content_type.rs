use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct AudioContentType;

impl AudioContentType {
    pub const MPEG: &str = "audio/mpeg";
    pub const OGG: &str = "audio/ogg";
    pub const WAV: &str = "audio/wav";
    pub const AAC: &str = "audio/aac";
    pub const FLAC: &str = "audio/flac";
    pub const WEBM: &str = "audio/webm";
}

impl ConstantTrait for AudioContentType {
    fn kind(&self) -> &'static str {
        "AudioContentType"
    }
}


impl MimeConstantTrait for AudioContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_content_types() {
        assert!(AudioContentType::MPEG.starts_with("audio/"));
    }
}
