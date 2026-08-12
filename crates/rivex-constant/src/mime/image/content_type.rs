use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct ImageContentType;

impl ImageContentType {
    pub const PNG: &str = "image/png";
    pub const JPEG: &str = "image/jpeg";
    pub const GIF: &str = "image/gif";
    pub const SVG: &str = "image/svg+xml";
    pub const WEBP: &str = "image/webp";
    pub const BMP: &str = "image/bmp";
    pub const TIFF: &str = "image/tiff";
    pub const ICO: &str = "image/x-icon";
}

impl ConstantTrait for ImageContentType {
    fn kind(&self) -> &'static str {
        "ImageContentType"
    }
}


impl MimeConstantTrait for ImageContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_content_types() {
        assert!(ImageContentType::PNG.starts_with("image/"));
        assert!(ImageContentType::SVG.starts_with("image/"));
    }
}
