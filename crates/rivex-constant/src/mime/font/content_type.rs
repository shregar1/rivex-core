use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct FontContentType;

impl FontContentType {
    pub const TTF: &str = "font/ttf";
    pub const OTF: &str = "font/otf";
    pub const WOFF: &str = "font/woff";
    pub const WOFF2: &str = "font/woff2";
    pub const TTC: &str = "font/collection";
    pub const EOT: &str = "application/vnd.ms-fontobject";
}

impl ConstantTrait for FontContentType {
    fn kind(&self) -> &'static str {
        "FontContentType"
    }
}


impl MimeConstantTrait for FontContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_font_content_types() {
        assert!(FontContentType::TTF.starts_with("font/"));
        assert!(FontContentType::WOFF2.starts_with("font/"));
    }
}
