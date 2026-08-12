use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct DocumentFormat;

impl DocumentFormat {
    pub const PDF: &str = "pdf";
    pub const DOC: &str = "doc";
    pub const DOCX: &str = "docx";
    pub const XLS: &str = "xls";
    pub const XLSX: &str = "xlsx";
    pub const PPT: &str = "ppt";
    pub const PPTX: &str = "pptx";
    pub const ODT: &str = "odt";
    pub const ODS: &str = "ods";
    pub const ODP: &str = "odp";
    pub const PAGES: &str = "pages";
    pub const NUMBERS: &str = "numbers";
    pub const KEY: &str = "key";
    pub const EPUB: &str = "epub";
    pub const MOBI: &str = "mobi";
    pub const AZW: &str = "azw";
    pub const AZW3: &str = "azw3";
    pub const FB2: &str = "fb2";
    pub const DJVU: &str = "djvu";
    pub const PS: &str = "ps";
    pub const EPS: &str = "eps";
    pub const INDD: &str = "indd";
    pub const IDML: &str = "idml";
    pub const QXD: &str = "qxd";
}

impl ConstantTrait for DocumentFormat {
    fn kind(&self) -> &'static str {
        "DocumentFormat"
    }
}


impl MimeConstantTrait for DocumentFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_formats() {
        assert_eq!(DocumentFormat::PDF, "pdf");
        assert_eq!(DocumentFormat::DOCX, "docx");
        assert_eq!(DocumentFormat::EPUB, "epub");
    }
}
