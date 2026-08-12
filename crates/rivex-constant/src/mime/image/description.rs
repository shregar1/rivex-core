use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct ImageDescription;

impl ImageDescription {
    pub const PNG: &str =
        "Portable Network Graphics — lossless raster format with alpha transparency, used widely on the web.";
    pub const JPEG: &str =
        "Joint Photographic Experts Group — lossy compression for photographic images.";
    pub const GIF: &str =
        "Graphics Interchange Format — lossless format supporting animation and limited transparency.";
    pub const SVG: &str =
        "Scalable Vector Graphics — XML-based vector image format that scales without quality loss.";
    pub const WEBP: &str =
        "WebP — modern image format by Google offering both lossy and lossless compression with small file sizes.";
    pub const BMP: &str =
        "Bitmap — uncompressed raster format native to Windows.";
    pub const TIFF: &str =
        "Tagged Image File Format — flexible raster format commonly used in publishing and photography.";
    pub const ICO: &str =
        "Icon — small raster format used for favicons and application icons.";
}

impl ConstantTrait for ImageDescription {
    fn kind(&self) -> &'static str {
        "ImageDescription"
    }
}


impl MimeConstantTrait for ImageDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!ImageDescription::PNG.is_empty());
        assert!(!ImageDescription::SVG.is_empty());
    }
}
