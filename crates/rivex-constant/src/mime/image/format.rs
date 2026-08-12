use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct ImageFormat;

impl ImageFormat {
    pub const PNG: &str = "png";
    pub const JPEG: &str = "jpeg";
    pub const GIF: &str = "gif";
    pub const SVG: &str = "svg+xml";
    pub const WEBP: &str = "webp";
    pub const BMP: &str = "bmp";
    pub const TIFF: &str = "tiff";
    pub const ICO: &str = "x-icon";
}

impl ConstantTrait for ImageFormat {
    fn kind(&self) -> &'static str {
        "ImageFormat"
    }
}


impl MimeConstantTrait for ImageFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_image_formats() {
        assert_eq!(ImageFormat::PNG, "png");
        assert_eq!(ImageFormat::JPEG, "jpeg");
        assert_eq!(ImageFormat::GIF, "gif");
    }
}
