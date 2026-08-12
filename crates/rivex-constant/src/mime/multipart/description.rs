use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct MultipartDescription;

impl MultipartDescription {
    pub const FORM_DATA: &str = "Multipart form data — used by HTML forms and HTTP APIs to submit files and large payloads.";
    pub const MIXED: &str = "Multipart mixed — a container of independent parts each with its own content type.";
    pub const ALTERNATIVE: &str = "Multipart alternative — multiple representations of the same content (e.g. plain + HTML).";
    pub const RELATED: &str = "Multipart related — parts that reference each other (e.g. a document with embedded images).";
    pub const BYTERANGES: &str = "Multipart byteranges — used by HTTP to send multiple byte ranges of a single resource.";
    pub const SIGNED: &str = "Multipart signed — body parts with an accompanying digital signature.";
    pub const ENCRYPTED: &str = "Multipart encrypted — body parts that have been encrypted as a single MIME entity.";
    pub const DIGEST: &str = "Multipart digest — a collection of messages aggregated for delivery.";
}

impl ConstantTrait for MultipartDescription {
    fn kind(&self) -> &'static str {
        "MultipartDescription"
    }
}


impl MimeConstantTrait for MultipartDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!MultipartDescription::FORM_DATA.is_empty());
        assert!(!MultipartDescription::MIXED.is_empty());
    }
}
