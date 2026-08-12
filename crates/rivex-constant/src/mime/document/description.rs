use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct DocumentDescription;

impl DocumentDescription {
    pub const PDF: &str = "Portable Document Format — fixed-layout document that preserves formatting across platforms.";
    pub const DOC: &str = "Microsoft Word binary document — legacy Word format up to 2003.";
    pub const DOCX: &str = "Microsoft Word Open XML — modern Word format based on XML and ZIP.";
    pub const XLS: &str = "Microsoft Excel binary spreadsheet — legacy Excel format up to 2003.";
    pub const XLSX: &str = "Microsoft Excel Open XML — modern Excel format based on XML and ZIP.";
    pub const PPT: &str = "Microsoft PowerPoint binary presentation — legacy PowerPoint format.";
    pub const PPTX: &str = "Microsoft PowerPoint Open XML — modern PowerPoint format based on XML and ZIP.";
    pub const ODT: &str = "OpenDocument Text — open standard for word processing documents.";
    pub const ODS: &str = "OpenDocument Spreadsheet — open standard for spreadsheet documents.";
    pub const ODP: &str = "OpenDocument Presentation — open standard for presentation documents.";
    pub const EPUB: &str = "Electronic Publication — open e-book format with reflowable content.";
    pub const MOBI: &str = "Mobipocket e-book format — used by Amazon Kindle prior to AZW3/EPUB.";
    pub const AZW: &str = "Amazon Kindle e-book format.";
    pub const AZW3: &str = "Amazon Kindle KF8 — successor to MOBI with HTML5 and CSS support.";
    pub const FB2: &str = "FictionBook — XML-based e-book format popular in Russia.";
    pub const DJVU: &str = "DjVu — scanned document compression format optimized for high-resolution pages.";
    pub const PS: &str = "PostScript — page description language used for printing.";
    pub const EPS: &str = "Encapsulated PostScript — PostScript subset for embedding in other documents.";
    pub const INDD: &str = "Adobe InDesign document — professional publishing layout file.";
}

impl ConstantTrait for DocumentDescription {
    fn kind(&self) -> &'static str {
        "DocumentDescription"
    }
}


impl MimeConstantTrait for DocumentDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!DocumentDescription::PDF.is_empty());
        assert!(!DocumentDescription::EPUB.is_empty());
    }
}
