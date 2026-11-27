use super::abstraction::ConstantTrait;
use super::protocol::http::version::HTTPVersion;

pub struct Version;

impl Version {
    pub const VERSION: &str = env!("CARGO_PKG_VERSION");
    pub const VERSION_MAJOR: u32 = 0;
    pub const VERSION_MINOR: u32 = 1;
    pub const VERSION_PATCH: u32 = 0;

    pub const NAME: &str = "rivex";
    pub const FULL_NAME: &str = "Rivex Core";

    pub const RUST_VERSION_MIN: &str = "1.75";

    pub const SUPPORTED_HTTP_VERSIONS: &[&str] = &[HTTPVersion::HTTP_1_1];
    pub const DEFAULT_HTTP_VERSION: &str = HTTPVersion::HTTP_1_1;

    pub const SUPPORTED_PROTOCOLS: &[&str] = &["http", "ws", "wss"];
}

impl ConstantTrait for Version {
    fn kind(&self) -> &'static str {
        "Version"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_non_empty() {
        assert!(!Version::VERSION.is_empty());
    }

    #[test]
    fn test_version_tuple_matches() {
        let parts: Vec<u32> = Version::VERSION
            .split('.')
            .filter_map(|p| p.parse().ok())
            .collect();
        assert!(parts.len() >= 3);
        assert_eq!(parts[0], Version::VERSION_MAJOR);
        assert_eq!(parts[1], Version::VERSION_MINOR);
        assert_eq!(parts[2], Version::VERSION_PATCH);
    }

    #[test]
    fn test_name_set() {
        assert!(!Version::NAME.is_empty());
        assert!(!Version::FULL_NAME.is_empty());
    }

    #[test]
    fn test_supported_protocols() {
        assert!(!Version::SUPPORTED_PROTOCOLS.is_empty());
    }
}
