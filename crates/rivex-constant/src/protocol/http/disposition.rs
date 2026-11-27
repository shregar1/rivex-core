use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;

pub struct ContentDisposition;

impl ContentDisposition {
    pub const CONTENT_DISPOSITION: &str = "content-disposition";
    pub const ATTACHMENT: &str = "attachment";
    pub const INLINE: &str = "inline";
    pub const FORM_DATA: &str = "form-data";
    pub const FILENAME_STAR: &str = "filename*";
    pub const UTF8_ENCODED_FORMAT: &str = "UTF-8''";
}

impl ConstantTrait for ContentDisposition {
    fn kind(&self) -> &'static str {
        "ContentDisposition"
    }
}

impl HTTPConstantTrait for ContentDisposition {
    fn http_kind(&self) -> &'static str {
        "disposition"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_disposition_header() {
        assert_eq!(ContentDisposition::CONTENT_DISPOSITION, "content-disposition");
    }

    #[test]
    fn test_disposition_types() {
        assert_eq!(ContentDisposition::ATTACHMENT, "attachment");
        assert_eq!(ContentDisposition::INLINE, "inline");
        assert_eq!(ContentDisposition::FORM_DATA, "form-data");
    }

    #[test]
    fn test_filename_format() {
        assert_eq!(ContentDisposition::FILENAME_STAR, "filename*");
        assert_eq!(ContentDisposition::UTF8_ENCODED_FORMAT, "UTF-8''");
    }
}