use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;
use super::abstraction::ResponseConstantTrait;

pub struct ResponseEntity;

impl ResponseEntity {
    pub const BODY: &str = "body";
    pub const HEADER: &str = "header";
    pub const JSON: &str = "json";
    pub const RAW: &str = "raw";
    pub const TEXT: &str = "text";
    pub const URL_ENCODED: &str = "url-encoded";
    pub const COOKIE: &str = "cookie";
    pub const CACHE: &str = "cache";
    pub const CONTENT: &str = "content";
    pub const STATUS: &str = "status";
    pub const NEGOTIATION: &str = "negotiation";
}

impl ConstantTrait for ResponseEntity {
    fn kind(&self) -> &'static str {
        "ResponseEntity"
    }
}

impl HTTPConstantTrait for ResponseEntity {
    fn http_kind(&self) -> &'static str {
        "entity"
    }
}

impl ResponseConstantTrait for ResponseEntity {
    fn response_kind(&self) -> &'static str {
        "entity"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entity_names() {
        assert_eq!(ResponseEntity::BODY, "body");
        assert_eq!(ResponseEntity::HEADER, "header");
        assert_eq!(ResponseEntity::JSON, "json");
        assert_eq!(ResponseEntity::RAW, "raw");
        assert_eq!(ResponseEntity::TEXT, "text");
        assert_eq!(ResponseEntity::URL_ENCODED, "url-encoded");
        assert_eq!(ResponseEntity::COOKIE, "cookie");
        assert_eq!(ResponseEntity::CACHE, "cache");
        assert_eq!(ResponseEntity::CONTENT, "content");
        assert_eq!(ResponseEntity::STATUS, "status");
        assert_eq!(ResponseEntity::NEGOTIATION, "negotiation");
    }
}
