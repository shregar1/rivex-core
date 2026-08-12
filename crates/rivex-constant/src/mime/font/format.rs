use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct FontFormat;

impl FontFormat {
    pub const TTF: &str = "ttf";
    pub const OTF: &str = "otf";
    pub const WOFF: &str = "woff";
    pub const WOFF2: &str = "woff2";
    pub const TTC: &str = "ttc";
    pub const PFB: &str = "pfb";
    pub const PFM: &str = "pfm";
    pub const EOT: &str = "eot";
}

impl ConstantTrait for FontFormat {
    fn kind(&self) -> &'static str {
        "FontFormat"
    }
}


impl MimeConstantTrait for FontFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_font_formats() {
        assert_eq!(FontFormat::TTF, "ttf");
        assert_eq!(FontFormat::WOFF2, "woff2");
    }
}
