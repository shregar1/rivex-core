use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct AudioFormat;

impl AudioFormat {
    pub const MPEG: &str = "mpeg";
    pub const OGG: &str = "ogg";
    pub const WAV: &str = "wav";
    pub const AAC: &str = "aac";
    pub const FLAC: &str = "flac";
    pub const WEBM: &str = "webm";
}

impl ConstantTrait for AudioFormat {
    fn kind(&self) -> &'static str {
        "AudioFormat"
    }
}


impl MimeConstantTrait for AudioFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_formats() {
        assert_eq!(AudioFormat::MPEG, "mpeg");
        assert_eq!(AudioFormat::WAV, "wav");
    }
}
