use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;

pub struct HTTPVersion;

impl HTTPVersion {
    pub const HTTP_1_0: &str = "HTTP/1.0";
    pub const HTTP_1_1: &str = "HTTP/1.1";
    pub const HTTP_2: &str = "HTTP/2";
    pub const HTTP_3: &str = "HTTP/3";
}

impl ConstantTrait for HTTPVersion {
    fn kind(&self) -> &'static str {
        "HTTPVersion"
    }
}

impl HTTPConstantTrait for HTTPVersion {
    fn http_kind(&self) -> &'static str {
        "version"
    }
}

pub struct Alpn;

impl Alpn {
    pub const HTTP_1_1: &str = "http/1.1";
    pub const H2: &str = "h2";
    pub const H3: &str = "h3";

    pub const DEFAULT_ALPN: &[&str] = &[Alpn::H2, Alpn::HTTP_1_1];
}

impl ConstantTrait for Alpn {
    fn kind(&self) -> &'static str {
        "Alpn"
    }
}

impl HTTPConstantTrait for Alpn {
    fn http_kind(&self) -> &'static str {
        "alpn"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_http_versions() {
        assert_eq!(HTTPVersion::HTTP_1_0, "HTTP/1.0");
        assert_eq!(HTTPVersion::HTTP_1_1, "HTTP/1.1");
        assert_eq!(HTTPVersion::HTTP_2, "HTTP/2");
        assert_eq!(HTTPVersion::HTTP_3, "HTTP/3");
    }

    #[test]
    fn test_alpn_ids() {
        assert_eq!(Alpn::H2, "h2");
        assert_eq!(Alpn::H3, "h3");
        assert_eq!(Alpn::HTTP_1_1, "http/1.1");
        assert_eq!(Alpn::DEFAULT_ALPN, &["h2", "http/1.1"]);
    }
}