use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;
use super::request::negotiation::RequestNegotiation;

pub struct Language;

impl Language {
    pub const ACCEPT_LANGUAGE: &str = RequestNegotiation::ACCEPT_LANGUAGE;
    pub const CONTENT_LANGUAGE: &str = "content-language";

    pub const DEFAULT_ACCEPT_LANGUAGE: &str = "en-US,en;q=0.9";
    pub const DEFAULT_CONTENT_LANGUAGE: &str = "en-US";

    pub const Q_MAX: &str = "1.0";
    pub const Q_HIGH: &str = "0.9";
    pub const Q_MEDIUM: &str = "0.7";
    pub const Q_LOW: &str = "0.5";
}

impl ConstantTrait for Language {
    fn kind(&self) -> &'static str {
        "Language"
    }
}

impl HTTPConstantTrait for Language {
    fn http_kind(&self) -> &'static str {
        "language"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_language_headers() {
        assert_eq!(Language::ACCEPT_LANGUAGE, RequestNegotiation::ACCEPT_LANGUAGE);
        assert_eq!(Language::CONTENT_LANGUAGE, "content-language");
    }

    #[test]
    fn test_language_defaults() {
        assert_eq!(Language::DEFAULT_ACCEPT_LANGUAGE, "en-US,en;q=0.9");
        assert_eq!(Language::DEFAULT_CONTENT_LANGUAGE, "en-US");
        assert_eq!(Language::Q_HIGH, "0.9");
        assert_eq!(Language::Q_LOW, "0.5");
    }
}