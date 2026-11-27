//! Audio file-type utilities.

use super::abstraction::FileTypeTrait;
use crate::abstraction::UtilityTrait;

/// Audio utility: MIME detection from magic bytes and
/// extensions.
pub struct AudioUtil;

impl AudioUtil {
    /// Detect a common audio MIME type from the leading bytes of
    /// `data`. Returns `None` when no signature matches.
    pub fn mime_from_bytes(data: &[u8]) -> Option<&'static str> {
        if data.len() >= 4 && &data[..4] == b"fLaC" {
            return Some("audio/flac");
        }
        if data.len() >= 4 && &data[..4] == b"OggS" {
            return Some("audio/ogg");
        }
        if data.len() >= 3 && &data[..3] == b"ID3" {
            return Some("audio/mpeg");
        }
        if data.len() >= 2 && &data[..2] == [0xFF, 0xFB] {
            return Some("audio/mpeg");
        }
        if data.len() >= 4 && &data[..4] == b"RIFF"
            && data.len() >= 12
            && &data[8..12] == b"WAVE"
        {
            return Some("audio/wav");
        }
        if data.len() >= 4 && &data[..4] == b"fLaC" {
            return Some("audio/flac");
        }
        None
    }

    /// Map a file extension to a common audio MIME type.
    pub fn mime_from_extension(ext: &str) -> Option<&'static str> {
        match ext.to_ascii_lowercase().as_str() {
            "mp3" => Some("audio/mpeg"),
            "wav" => Some("audio/wav"),
            "flac" => Some("audio/flac"),
            "ogg" => Some("audio/ogg"),
            "m4a" | "aac" => Some("audio/aac"),
            "oga" => Some("audio/ogg"),
            "opus" => Some("audio/opus"),
            "wma" => Some("audio/x-ms-wma"),
            "aiff" | "aif" => Some("audio/aiff"),
            _ => None,
        }
    }
}

impl UtilityTrait for AudioUtil {
    fn utility_kind(&self) -> &'static str {
        "audio"
    }
}

impl FileTypeTrait for AudioUtil {
    fn file_kind(&self) -> &'static str {
        "audio"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_flac() {
        assert_eq!(AudioUtil::mime_from_bytes(b"fLaCxxxx"), Some("audio/flac"));
    }

    #[test]
    fn detects_wav() {
        assert_eq!(
            AudioUtil::mime_from_bytes(b"RIFF\x00\x00\x00\x00WAVEfmt "),
            Some("audio/wav")
        );
    }

    #[test]
    fn detects_ogg() {
        assert_eq!(AudioUtil::mime_from_bytes(b"OggSxxxx"), Some("audio/ogg"));
    }

    #[test]
    fn detects_mp3_via_id3() {
        assert_eq!(AudioUtil::mime_from_bytes(b"ID3xxxx"), Some("audio/mpeg"));
    }

    #[test]
    fn unknown_bytes() {
        assert!(AudioUtil::mime_from_bytes(b"plain text").is_none());
    }

    #[test]
    fn extension_lookup() {
        assert_eq!(AudioUtil::mime_from_extension("mp3"), Some("audio/mpeg"));
        assert_eq!(AudioUtil::mime_from_extension("FLAC"), Some("audio/flac"));
        assert!(AudioUtil::mime_from_extension("xyz").is_none());
    }

    #[test]
    fn file_kind() {
        assert_eq!(AudioUtil.file_kind(), "audio");
    }
}
