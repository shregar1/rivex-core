use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct TextFormat;

impl TextFormat {
    pub const PLAIN: &str = "plain";
    pub const HTML: &str = "html";
    pub const CSS: &str = "css";
    pub const JAVASCRIPT: &str = "javascript";
    pub const XML: &str = "xml";
    pub const CSV: &str = "csv";
    pub const MARKDOWN: &str = "markdown";
    pub const RICH_TEXT: &str = "rtf";
}

impl ConstantTrait for TextFormat {
    fn kind(&self) -> &'static str {
        "TextFormat"
    }
}


impl MimeConstantTrait for TextFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_formats() {
        assert_eq!(TextFormat::PLAIN, "plain");
        assert_eq!(TextFormat::HTML, "html");
        assert_eq!(TextFormat::CSS, "css");
        assert_eq!(TextFormat::JAVASCRIPT, "javascript");
        assert_eq!(TextFormat::XML, "xml");
    }
}
