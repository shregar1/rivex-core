use crate::abstraction::ConstantTrait;

pub struct ResponseContent;

impl ResponseContent {

    pub const TYPE: &str = "content-type";
    pub const LENGTH: &str = "content-length";
    pub const ENCODING: &str = "content-encoding";
    pub const LANGUAGE: &str = "content-language";
    pub const LOCATION: &str = "content-location";
    pub const RANGE: &str = "content-range";
    pub const TRANSFER_ENCODING: &str = "transfer-encoding";

}

impl ConstantTrait for ResponseContent {
    fn kind(&self) -> &'static str {
        "ResponseContent"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_body_headers() {
        assert_eq!(ResponseContent::TYPE, "content-type");
        assert_eq!(ResponseContent::LENGTH, "content-length");
        assert_eq!(ResponseContent::RANGE, "content-range");
    }
}
