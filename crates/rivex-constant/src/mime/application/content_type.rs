use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct ApplicationContentType;

impl ApplicationContentType {
    pub const WASM: &str = "application/wasm";
    pub const OCTET: &str = "application/octet-stream";
    pub const APK: &str = "application/vnd.android.package-archive";
    pub const IPA: &str = "application/x-ios-app";
    pub const JAR: &str = "application/java-archive";
    pub const WAR: &str = "application/x-java-web-archive";
    pub const JSON: &str = "application/json";
    pub const SQL: &str = "application/sql";
    pub const GRAPHQL: &str = "application/graphql";
    pub const WEB_MANIFEST: &str = "application/manifest+json";
    pub const X_WWW_FORM_URLENCODED: &str = "application/x-www-form-urlencoded";
}

impl ConstantTrait for ApplicationContentType {
    fn kind(&self) -> &'static str {
        "ApplicationContentType"
    }
}


impl MimeConstantTrait for ApplicationContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_application_content_types() {
        assert!(ApplicationContentType::WASM.starts_with("application/"));
        assert!(ApplicationContentType::OCTET.starts_with("application/"));
    }
}
