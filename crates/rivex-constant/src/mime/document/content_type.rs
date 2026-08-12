use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct DocumentContentType;

impl DocumentContentType {
    pub const PDF: &str = "application/pdf";
    pub const DOC: &str = "application/msword";
    pub const DOCX: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    pub const XLS: &str = "application/vnd.ms-excel";
    pub const XLSX: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
    pub const PPT: &str = "application/vnd.ms-powerpoint";
    pub const PPTX: &str = "application/vnd.openxmlformats-officedocument.presentationml.presentation";
    pub const ODT: &str = "application/vnd.oasis.opendocument.text";
    pub const ODS: &str = "application/vnd.oasis.opendocument.spreadsheet";
    pub const ODP: &str = "application/vnd.oasis.opendocument.presentation";
    pub const EPUB: &str = "application/epub+zip";
    pub const MOBI: &str = "application/x-mobipocket-ebook";
    pub const FB2: &str = "application/x-fictionbook+xml";
    pub const DJVU: &str = "image/vnd.djvu";
    pub const PS: &str = "application/postscript";
    pub const EPS: &str = "application/postscript";
    pub const INDD: &str = "application/x-indesign";
}

impl ConstantTrait for DocumentContentType {
    fn kind(&self) -> &'static str {
        "DocumentContentType"
    }
}


impl MimeConstantTrait for DocumentContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_content_types() {
        assert!(DocumentContentType::PDF.starts_with("application/"));
        assert!(DocumentContentType::EPUB.starts_with("application/"));
    }
}
