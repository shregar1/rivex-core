use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct TextDescription;

impl TextDescription {
    pub const PLAIN: &str =
        "Plain unformatted text with UTF-8 encoding — the default for simple bodies.";
    pub const HTML: &str =
        "HyperText Markup Language — used for web pages and rich documents.";
    pub const CSS: &str =
        "Cascading Style Sheets — used to style HTML or XML documents.";
    pub const JAVASCRIPT: &str =
        "JavaScript source code — used for client- and server-side scripting.";
    pub const XML: &str =
        "Extensible Markup Language — used for structured data interchange.";
    pub const CSV: &str =
        "Comma-Separated Values — tabular text format for spreadsheets and data export.";
    pub const MARKDOWN: &str =
        "Markdown — lightweight plain-text markup that converts to HTML.";
    pub const RICH_TEXT: &str =
        "Rich Text Format — document format with basic formatting like bold and italic.";
}

impl ConstantTrait for TextDescription {
    fn kind(&self) -> &'static str {
        "TextDescription"
    }
}


impl MimeConstantTrait for TextDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!TextDescription::PLAIN.is_empty());
        assert!(!TextDescription::HTML.is_empty());
    }
}
