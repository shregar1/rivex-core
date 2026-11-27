use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct TextContentType;

impl TextContentType {
    pub const PLAIN: &str = "text/plain";
    pub const HTML: &str = "text/html";
    pub const CSS: &str = "text/css";
    pub const JAVASCRIPT: &str = "text/javascript";
    pub const XML: &str = "application/xml";
    pub const CSV: &str = "text/csv";
    pub const MARKDOWN: &str = "text/markdown";
    pub const RICH_TEXT: &str = "application/rtf";
    pub const EVENT_STREAM: &str = "text/event-stream";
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
