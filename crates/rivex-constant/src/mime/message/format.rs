use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct MessageFormat;

impl MessageFormat {
    pub const EML: &str = "eml";
    pub const MSG: &str = "msg";
    pub const MBOX: &str = "mbox";
    pub const MIME: &str = "mime";
    pub const ICS: &str = "ics";
    pub const VCF: &str = "vcf";
    pub const MAILDIR: &str = "maildir";
}

impl ConstantTrait for MessageFormat {
    fn kind(&self) -> &'static str {
        "MessageFormat"
    }
}


impl MimeConstantTrait for MessageFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_formats() {
        assert_eq!(MessageFormat::EML, "eml");
        assert_eq!(MessageFormat::ICS, "ics");
    }
}
