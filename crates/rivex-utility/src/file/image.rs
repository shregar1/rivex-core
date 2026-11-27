//! Image file-type utilities.

use super::abstraction::FileTypeTrait;
use crate::abstraction::UtilityTrait;

/// Image utility: MIME detection from magic bytes and
/// extensions.
pub struct ImageUtil;

impl ImageUtil {
    /// Detect a common image MIME type from the leading bytes of
    /// `data`. Returns `None` when no signature matches.
    pub fn mime_from_bytes(data: &[u8]) -> Option<&'static str> {
        if data.len() >= 8 && &data[..8] == b"\x89PNG\r\n\x1a\n" {
            return Some("image/png");
        }
        if data.len() >= 3 && &data[..3] == b"\xFF\xD8\xFF" {
            return Some("image/jpeg");
        }
        if data.len() >= 6 && (&data[..6] == b"GIF87a" || &data[..6] == b"GIF89a") {
            return Some("image/gif");
        }
        if data.len() >= 2 && &data[..2] == b"BM" {
            return Some("image/bmp");
        }
        if data.len() >= 4 && &data[..4] == b"RIFF"
            && data.len() >= 12
            && &data[8..12] == b"WEBP"
        {
            return Some("image/webp");
        }
        None
    }

    /// Map a file extension to a common image MIME type.
    pub fn mime_from_extension(ext: &str) -> Option<&'static str> {
        match ext.to_ascii_lowercase().as_str() {
            "png" => Some("image/png"),
            "jpg" | "jpeg" => Some("image/jpeg"),
            "gif" => Some("image/gif"),
            "bmp" => Some("image/bmp"),
            "webp" => Some("image/webp"),
            "svg" => Some("image/svg+xml"),
            "ico" => Some("image/x-icon"),
            "tiff" | "tif" => Some("image/tiff"),
            _ => None,
        }
    }
}

impl UtilityTrait for ImageUtil {
    fn utility_kind(&self) -> &'static str {
        "image"
    }
}

impl FileTypeTrait for ImageUtil {
    fn file_kind(&self) -> &'static str {
        "image"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_png() {
        assert_eq!(ImageUtil::mime_from_bytes(b"\x89PNG\r\n\x1a\nrest"), Some("image/png"));
    }

    #[test]
    fn detects_jpeg() {
        assert_eq!(ImageUtil::mime_from_bytes(b"\xFF\xD8\xFFxx"), Some("image/jpeg"));
    }

    #[test]
    fn detects_webp() {
        assert_eq!(
            ImageUtil::mime_from_bytes(b"RIFF\x00\x00\x00\x00WEBPvp8"),
            Some("image/webp")
        );
    }

    #[test]
    fn unknown_bytes() {
        assert!(ImageUtil::mime_from_bytes(b"plain text").is_none());
    }

    #[test]
    fn extension_lookup() {
        assert_eq!(ImageUtil::mime_from_extension("png"), Some("image/png"));
        assert_eq!(ImageUtil::mime_from_extension("JPG"), Some("image/jpeg"));
        assert!(ImageUtil::mime_from_extension("xyz").is_none());
    }

    #[test]
    fn file_kind() {
        assert_eq!(ImageUtil.file_kind(), "image");
    }
}
