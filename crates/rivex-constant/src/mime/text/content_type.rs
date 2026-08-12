use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct TextContentType;

impl TextContentType {
    pub const PLAIN: &str = "text/plain; charset=utf-8";
    pub const HTML: &str = "text/html; charset=utf-8";
    pub const CSS: &str = "text/css; charset=utf-8";
    pub const JAVASCRIPT: &str = "text/javascript; charset=utf-8";
    pub const XML: &str = "application/xml; charset=utf-8";
    pub const CSV: &str = "text/csv; charset=utf-8";
    pub const MARKDOWN: &str = "text/markdown; charset=utf-8";
    pub const RICH_TEXT: &str = "application/rtf";
}

impl ConstantTrait for TextContentType {
    fn kind(&self) -> &'static str {
        "TextContentType"
    }
}


impl MimeConstantTrait for TextContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_content_types() {
        assert!(TextContentType::PLAIN.starts_with("text/"));
        assert!(TextContentType::HTML.starts_with("text/"));
    }
}
