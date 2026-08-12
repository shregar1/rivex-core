use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct AudioDescription;

impl AudioDescription {
    pub const MPEG: &str =
        "MPEG Audio Layer III (MP3) — lossy compression for music and general audio.";
    pub const OGG: &str =
        "Ogg Vorbis — open lossy audio container with smaller files than MP3 at similar quality.";
    pub const WAV: &str =
        "Waveform Audio File Format — uncompressed audio, commonly used in professional recording.";
    pub const AAC: &str =
        "Advanced Audio Coding — lossy compression successor to MP3, used by iTunes, YouTube, and streaming services.";
    pub const FLAC: &str =
        "Free Lossless Audio Codec — lossless compression that preserves original quality.";
    pub const WEBM: &str =
        "WebM audio — royalty-free open container typically containing Vorbis or Opus audio.";
}

impl ConstantTrait for AudioDescription {
    fn kind(&self) -> &'static str {
        "AudioDescription"
    }
}


impl MimeConstantTrait for AudioDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!AudioDescription::MPEG.is_empty());
        assert!(!AudioDescription::FLAC.is_empty());
    }
}
