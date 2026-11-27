//! Video file-type utilities.

use super::abstraction::FileTypeTrait;
use crate::abstraction::UtilityTrait;

/// Video utility: MIME detection from magic bytes and extensions.
pub struct VideoUtil;

impl VideoUtil {
    /// Detect a common video MIME type from the leading bytes of
    /// `data`. Returns `None` when no signature matches.
    pub fn mime_from_bytes(data: &[u8]) -> Option<&'static str> {
        if data.len() >= 4 && &data[..4] == b"\x1A\x45\xDF\xA3" {
            return Some("video/matroska");
        }
        if data.len() >= 4 && &data[..4] == b"RIFF"
            && data.len() >= 12
            && &data[8..12] == b"AVI "
        {
            return Some("video/x-msvideo");
        }
        if data.len() >= 3 && &data[..3] == [0x00, 0x00, 0x01] {
            return Some("video/mpeg");
        }
        if data.len() >= 4 && &data[4..8] == b"ftyp" {
            return Some("video/mp4");
        }
        None
    }

    /// Map a file extension to a common video MIME type.
    pub fn mime_from_extension(ext: &str) -> Option<&'static str> {
        match ext.to_ascii_lowercase().as_str() {
            "mp4" | "m4v" => Some("video/mp4"),
            "webm" => Some("video/webm"),
            "mov" => Some("video/quicktime"),
            "avi" => Some("video/x-msvideo"),
            "mkv" => Some("video/matroska"),
            "ogv" => Some("video/ogg"),
            "wmv" => Some("video/x-ms-wmv"),
            "flv" => Some("video/x-flv"),
            "mpeg" | "mpg" => Some("video/mpeg"),
            "3gp" => Some("video/3gpp"),
            _ => None,
        }
    }
}

impl UtilityTrait for VideoUtil {
    fn utility_kind(&self) -> &'static str {
        "video"
    }
}

impl FileTypeTrait for VideoUtil {
    fn file_kind(&self) -> &'static str {
        "video"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_matroska() {
        assert_eq!(
            VideoUtil::mime_from_bytes(b"\x1A\x45\xDF\xA3xxxx"),
            Some("video/matroska")
        );
    }

    #[test]
    fn detects_avi() {
        assert_eq!(
            VideoUtil::mime_from_bytes(b"RIFF\x00\x00\x00\x00AVI xxxx"),
            Some("video/x-msvideo")
        );
    }

    #[test]
    fn detects_mp4() {
        assert_eq!(
            VideoUtil::mime_from_bytes(b"xxxxftypxxxx"),
            Some("video/mp4")
        );
    }

    #[test]
    fn unknown_bytes() {
        assert!(VideoUtil::mime_from_bytes(b"plain text").is_none());
    }

    #[test]
    fn extension_lookup() {
        assert_eq!(VideoUtil::mime_from_extension("mp4"), Some("video/mp4"));
        assert_eq!(VideoUtil::mime_from_extension("WEBM"), Some("video/webm"));
        assert!(VideoUtil::mime_from_extension("xyz").is_none());
    }

    #[test]
    fn file_kind() {
        assert_eq!(VideoUtil.file_kind(), "video");
    }
}
