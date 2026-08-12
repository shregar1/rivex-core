use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct MultipartFormat;

impl MultipartFormat {
    pub const FORM_DATA: &str = "form-data";
    pub const MIXED: &str = "mixed";
    pub const ALTERNATIVE: &str = "alternative";
    pub const RELATED: &str = "related";
    pub const BYTERANGES: &str = "byteranges";
    pub const SIGNED: &str = "signed";
    pub const ENCRYPTED: &str = "encrypted";
    pub const DIGEST: &str = "digest";
}

impl ConstantTrait for MultipartFormat {
    fn kind(&self) -> &'static str {
        "MultipartFormat"
    }
}


impl MimeConstantTrait for MultipartFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multipart_formats() {
        assert_eq!(MultipartFormat::FORM_DATA, "form-data");
        assert_eq!(MultipartFormat::MIXED, "mixed");
    }
}
