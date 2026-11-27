use crate::abstraction::ConstantTrait;

use super::abstraction::MimeConstantTrait;
use super::application::content_type::ApplicationContentType;
use super::document::content_type::DocumentContentType;
use super::multipart::content_type::MultipartContentType;
use super::text::content_type::TextContentType;

/// MIME types recognised by default by request validation gates.
/// The list deliberately omits ``text/xml`` and other unsafe
/// defaults; callers can tighten it via their own configuration.
pub struct ContentType;

impl ContentType {
    pub const APPLICATION_JSON: &str = ApplicationContentType::JSON;
    pub const MULTIPART_FORM_DATA: &str = MultipartContentType::FORM_DATA;
    pub const APPLICATION_X_WWW_FORM_URLENCODED: &str =
        ApplicationContentType::X_WWW_FORM_URLENCODED;
    pub const TEXT_PLAIN: &str = TextContentType::PLAIN;
    pub const TEXT_HTML: &str = TextContentType::HTML;
    pub const APPLICATION_OCTET_STREAM: &str = ApplicationContentType::OCTET;
    pub const APPLICATION_PDF: &str = DocumentContentType::PDF;
    pub const TEXT_EVENT_STREAM: &str = TextContentType::EVENT_STREAM;

    /// The default allow-list applied to mutating methods. Updates
    /// here are visible to every validation middleware that has not
    /// been configured with an explicit list.
    pub const DEFAULT_MUTATING_ALLOW_LIST: &[&str] = &[
        Self::APPLICATION_JSON,
        Self::APPLICATION_X_WWW_FORM_URLENCODED,
        Self::MULTIPART_FORM_DATA,
        Self::TEXT_PLAIN,
    ];
}

impl ConstantTrait for ContentType {
    fn kind(&self) -> &'static str {
        "ContentType"
    }
}

impl MimeConstantTrait for ContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_content_types_are_bare_mime() {
        assert_eq!(ContentType::APPLICATION_JSON, "application/json");
        assert_eq!(ContentType::TEXT_PLAIN, "text/plain");
        assert_eq!(ContentType::TEXT_HTML, "text/html");
        assert_eq!(ContentType::MULTIPART_FORM_DATA, "multipart/form-data");
        assert_eq!(
            ContentType::APPLICATION_X_WWW_FORM_URLENCODED,
            "application/x-www-form-urlencoded"
        );
        assert_eq!(ContentType::APPLICATION_OCTET_STREAM, "application/octet-stream");
        assert_eq!(ContentType::APPLICATION_PDF, "application/pdf");
        assert_eq!(ContentType::TEXT_EVENT_STREAM, "text/event-stream");
    }

    #[test]
    fn test_default_mutating_allow_list() {
        assert!(ContentType::DEFAULT_MUTATING_ALLOW_LIST.contains(&"application/json"));
        assert!(ContentType::DEFAULT_MUTATING_ALLOW_LIST.contains(&"text/plain"));
        assert!(!ContentType::DEFAULT_MUTATING_ALLOW_LIST.contains(&"text/xml"));
    }
}
