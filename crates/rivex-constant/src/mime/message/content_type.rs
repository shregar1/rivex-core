use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct MessageContentType;

impl MessageContentType {
    pub const EML: &str = "message/rfc822";
    pub const MSG: &str = "application/vnd.ms-outlook";
    pub const MIME: &str = "message/rfc822";
    pub const ICS: &str = "text/calendar";
    pub const VCF: &str = "text/vcard";
    pub const MAILDIR: &str = "message/rfc822";
}

impl ConstantTrait for MessageContentType {
    fn kind(&self) -> &'static str {
        "MessageContentType"
    }
}


impl MimeConstantTrait for MessageContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_content_types() {
        assert!(MessageContentType::EML.starts_with("message/"));
        assert!(MessageContentType::ICS.starts_with("text/"));
    }
}
