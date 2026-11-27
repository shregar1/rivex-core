use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;
use super::abstraction::RequestConstantTrait;

use http::Method;

pub struct RequestMethod;

impl RequestMethod {
    pub const GET: &str = "GET";
    pub const POST: &str = "POST";
    pub const PUT: &str = "PUT";
    pub const DELETE: &str = "DELETE";
    pub const PATCH: &str = "PATCH";
    pub const HEAD: &str = "HEAD";
    pub const OPTIONS: &str = "OPTIONS";
    pub const TRACE: &str = "TRACE";
    pub const CONNECT: &str = "CONNECT";
    pub const QUERY: &str = "QUERY";
    pub const METHODS: &[&str] = &[
        Self::GET,
        Self::HEAD,
        Self::POST,
        Self::PUT,
        Self::DELETE,
        Self::CONNECT,
        Self::OPTIONS,
        Self::TRACE,
        Self::PATCH,
        Self::QUERY,
    ];

    /// Return the `http::Method` corresponding to ``name``, or
    /// ``None`` when the verb is not recognised.
    pub fn parse(name: &str) -> Option<Method> {
        super::super::method_from_str(name)
    }

    /// True for verbs that conventionally carry a request body.
    pub fn is_mutating(name: &str) -> bool {
        matches!(name, Self::POST | Self::PUT | Self::PATCH | Self::DELETE)
    }
}

impl ConstantTrait for RequestMethod {
    fn kind(&self) -> &'static str {
        "RequestMethod"
    }
}

impl HTTPConstantTrait for RequestMethod {
    fn http_kind(&self) -> &'static str {
        "method"
    }
}

impl RequestConstantTrait for RequestMethod {
    fn request_kind(&self) -> &'static str {
        "method"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_methods_complete() {
        assert_eq!(RequestMethod::METHODS.len(), 10);
    }

    #[test]
    fn test_parse_known_methods() {
        assert_eq!(RequestMethod::parse("GET"), Some(Method::GET));
        assert_eq!(RequestMethod::parse("POST"), Some(Method::POST));
        assert_eq!(RequestMethod::parse("DELETE"), Some(Method::DELETE));
        assert_eq!(RequestMethod::parse("FOOBAR"), None);
        assert_eq!(RequestMethod::parse("get"), None); // case-sensitive
    }

    #[test]
    fn test_is_mutating_only_mutators() {
        assert!(RequestMethod::is_mutating("POST"));
        assert!(RequestMethod::is_mutating("PUT"));
        assert!(RequestMethod::is_mutating("PATCH"));
        assert!(RequestMethod::is_mutating("DELETE"));
        assert!(!RequestMethod::is_mutating("GET"));
        assert!(!RequestMethod::is_mutating("HEAD"));
        assert!(!RequestMethod::is_mutating("OPTIONS"));
    }
}
