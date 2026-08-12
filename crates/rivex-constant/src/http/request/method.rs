use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;
use super::abstraction::RequestConstantTrait;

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
}
