use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct MultipartContentType;

impl MultipartContentType {
    pub const FORM_DATA: &str = "multipart/form-data";
    pub const MIXED: &str = "multipart/mixed";
    pub const ALTERNATIVE: &str = "multipart/alternative";
    pub const RELATED: &str = "multipart/related";
    pub const BYTERANGES: &str = "multipart/byteranges";
    pub const SIGNED: &str = "multipart/signed";
    pub const ENCRYPTED: &str = "multipart/encrypted";
    pub const DIGEST: &str = "multipart/digest";
}

impl ConstantTrait for MultipartContentType {
    fn kind(&self) -> &'static str {
        "MultipartContentType"
    }
}


impl MimeConstantTrait for MultipartContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multipart_content_types() {
        assert!(MultipartContentType::FORM_DATA.starts_with("multipart/"));
    }
}
