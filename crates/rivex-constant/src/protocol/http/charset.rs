use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;

pub struct Charset;

impl Charset {
    pub const UTF_8: &str = "utf-8";
    pub const ISO_8859_1: &str = "iso-8859-1";
    pub const US_ASCII: &str = "us-ascii";
    pub const UTF_16: &str = "utf-16";
    pub const UTF_16BE: &str = "utf-16be";
    pub const UTF_16LE: &str = "utf-16le";
    pub const WINDOWS_1252: &str = "windows-1252";
}

impl ConstantTrait for Charset {
    fn kind(&self) -> &'static str {
        "Charset"
    }
}

impl HTTPConstantTrait for Charset {
    fn http_kind(&self) -> &'static str {
        "charset"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_charsets() {
        assert_eq!(Charset::UTF_8, "utf-8");
        assert_eq!(Charset::ISO_8859_1, "iso-8859-1");
        assert_eq!(Charset::US_ASCII, "us-ascii");
        assert_eq!(Charset::UTF_16, "utf-16");
    }
}
