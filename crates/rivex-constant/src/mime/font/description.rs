use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct FontDescription;

impl FontDescription {
    pub const TTF: &str = "TrueType Font — outline font format originally developed by Apple.";
    pub const OTF: &str = "OpenType Font — extension of TrueType with advanced typographic features.";
    pub const WOFF: &str = "Web Open Font Format — font format designed for use in web pages.";
    pub const WOFF2: &str = "WOFF 2.0 — improved compression version of WOFF using Brotli.";
    pub const TTC: &str = "TrueType Collection — multiple fonts bundled in a single file.";
    pub const EOT: &str = "Embedded OpenType — legacy Microsoft font format for the web.";
}

impl ConstantTrait for FontDescription {
    fn kind(&self) -> &'static str {
        "FontDescription"
    }
}


impl MimeConstantTrait for FontDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!FontDescription::TTF.is_empty());
        assert!(!FontDescription::WOFF2.is_empty());
    }
}
