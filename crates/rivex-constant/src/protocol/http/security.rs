use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;
use super::response::header::ResponseHeader;

pub struct SecurityHeader;

impl SecurityHeader {
    pub const CONTENT_SECURITY_POLICY: &str = "content-security-policy";
    pub const STRICT_TRANSPORT_SECURITY: &str = ResponseHeader::STRICT_TRANSPORT_SECURITY;
    pub const X_CONTENT_TYPE_OPTIONS: &str = "x-content-type-options";
    pub const X_FRAME_OPTIONS: &str = "x-frame-options";
    pub const REFERRER_POLICY: &str = "referrer-policy";
    pub const PERMISSIONS_POLICY: &str = "permissions-policy";
    pub const CROSS_ORIGIN_OPENER_POLICY: &str = "cross-origin-opener-policy";
    pub const CROSS_ORIGIN_RESOURCE_POLICY: &str = "cross-origin-resource-policy";
    pub const CROSS_ORIGIN_EMBEDDER_POLICY: &str = "cross-origin-embedder-policy";
    pub const CONTENT_SECURITY_POLICY_REPORT_ONLY: &str = "content-security-policy-report-only";
}

impl ConstantTrait for SecurityHeader {
    fn kind(&self) -> &'static str {
        "SecurityHeader"
    }
}

impl HTTPConstantTrait for SecurityHeader {
    fn http_kind(&self) -> &'static str {
        "security"
    }
}

pub struct SecurityHeaderValue;

impl SecurityHeaderValue {
    pub const NOSNIFF: &str = "nosniff";
    pub const SAME_ORIGIN: &str = "same-origin";
    pub const SAME_SITE: &str = "same-site";
    pub const DENY: &str = "deny";
    pub const NO_REFERRER: &str = "no-referrer";
    pub const STRICT_ORIGIN_WHEN_CROSS_ORIGIN: &str = "strict-origin-when-cross-origin";
    pub const NO_OPENERS: &str = "noopener-allow-popups";
}

impl ConstantTrait for SecurityHeaderValue {
    fn kind(&self) -> &'static str {
        "SecurityHeaderValue"
    }
}

impl HTTPConstantTrait for SecurityHeaderValue {
    fn http_kind(&self) -> &'static str {
        "security"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_security_headers() {
        assert_eq!(SecurityHeader::CONTENT_SECURITY_POLICY, "content-security-policy");
        assert_eq!(SecurityHeader::X_CONTENT_TYPE_OPTIONS, "x-content-type-options");
        assert_eq!(SecurityHeader::X_FRAME_OPTIONS, "x-frame-options");
        assert_eq!(SecurityHeader::REFERRER_POLICY, "referrer-policy");
        assert_eq!(SecurityHeader::PERMISSIONS_POLICY, "permissions-policy");
        assert_eq!(
            SecurityHeader::CROSS_ORIGIN_OPENER_POLICY,
            "cross-origin-opener-policy"
        );
        assert_eq!(
            SecurityHeader::STRICT_TRANSPORT_SECURITY,
            ResponseHeader::STRICT_TRANSPORT_SECURITY
        );
    }

    #[test]
    fn test_security_header_values() {
        assert_eq!(SecurityHeaderValue::NOSNIFF, "nosniff");
        assert_eq!(SecurityHeaderValue::SAME_ORIGIN, "same-origin");
        assert_eq!(
            SecurityHeaderValue::STRICT_ORIGIN_WHEN_CROSS_ORIGIN,
            "strict-origin-when-cross-origin"
        );
    }
}
