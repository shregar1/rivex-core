use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;

pub struct TransferCoding;

impl TransferCoding {
    pub const CHUNKED: &str = "chunked";
    pub const COMPRESS: &str = "compress";
    pub const DEFLATE: &str = "deflate";
    pub const GZIP: &str = "gzip";
    pub const IDENTITY: &str = "identity";
}

impl ConstantTrait for TransferCoding {
    fn kind(&self) -> &'static str {
        "TransferCoding"
    }
}

impl HTTPConstantTrait for TransferCoding {
    fn http_kind(&self) -> &'static str {
        "transfer"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transfer_codings() {
        assert_eq!(TransferCoding::CHUNKED, "chunked");
        assert_eq!(TransferCoding::COMPRESS, "compress");
        assert_eq!(TransferCoding::DEFLATE, "deflate");
        assert_eq!(TransferCoding::GZIP, "gzip");
        assert_eq!(TransferCoding::IDENTITY, "identity");
    }
}