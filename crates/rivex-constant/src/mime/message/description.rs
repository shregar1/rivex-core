use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct MessageDescription;

impl MessageDescription {
    pub const EML: &str = "Email message — RFC 822 formatted email file.";
    pub const MSG: &str = "Outlook message — Microsoft Outlook mail item.";
    pub const MBOX: &str = "MBOX — Unix mailbox format storing multiple email messages in a single file.";
    pub const MIME: &str = "MIME message — Multipurpose Internet Mail Extensions formatted message.";
    pub const ICS: &str = "iCalendar — calendar event exchange format.";
    pub const VCF: &str = "vCard — electronic business card format for contact information.";
    pub const MAILDIR: &str = "Maildir — per-message-file mailbox format used by many mail servers.";
}

impl ConstantTrait for MessageDescription {
    fn kind(&self) -> &'static str {
        "MessageDescription"
    }
}


impl MimeConstantTrait for MessageDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!MessageDescription::EML.is_empty());
        assert!(!MessageDescription::ICS.is_empty());
    }
}
