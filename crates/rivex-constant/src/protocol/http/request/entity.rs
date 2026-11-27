use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;
use super::abstraction::RequestConstantTrait;

pub struct RequestEntity;

impl RequestEntity {
    pub const BODY: &str = "body";
    pub const HEADER: &str = "header";
    pub const QUERY: &str = "query";
    pub const PATH: &str = "path";
    pub const FORM: &str = "form";
    pub const FILE: &str = "file";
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

impl ConstantTrait for RequestEntity {
    fn kind(&self) -> &'static str {
        "RequestEntity"
    }
}

impl HTTPConstantTrait for RequestEntity {
    fn http_kind(&self) -> &'static str {
        "entity"
    }
}

impl RequestConstantTrait for RequestEntity {
    fn request_kind(&self) -> &'static str {
        "entity"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entity_names() {
        assert_eq!(RequestEntity::BODY, "body");
        assert_eq!(RequestEntity::HEADER, "header");
        assert_eq!(RequestEntity::QUERY, "query");
        assert_eq!(RequestEntity::PATH, "path");
        assert_eq!(RequestEntity::FORM, "form");
        assert_eq!(RequestEntity::FILE, "file");
        assert_eq!(RequestEntity::JSON, "json");
        assert_eq!(RequestEntity::RAW, "raw");
        assert_eq!(RequestEntity::TEXT, "text");
        assert_eq!(RequestEntity::URL_ENCODED, "url-encoded");
        assert_eq!(RequestEntity::COOKIE, "cookie");
        assert_eq!(RequestEntity::CACHE, "cache");
        assert_eq!(RequestEntity::CONTENT, "content");
        assert_eq!(RequestEntity::STATUS, "status");
        assert_eq!(RequestEntity::NEGOTIATION, "negotiation");
    }
}
