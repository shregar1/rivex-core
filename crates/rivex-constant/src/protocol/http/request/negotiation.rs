use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;
use super::abstraction::RequestConstantTrait;

pub struct RequestNegotiation;

impl RequestNegotiation {
    pub const ACCEPT: &str = "accept";
    pub const ACCEPT_ENCODING: &str = "accept-encoding";
    pub const ACCEPT_LANGUAGE: &str = "accept-language";
    pub const ACCEPT_CHARSET: &str = "accept-charset";
}

impl ConstantTrait for RequestNegotiation {
    fn kind(&self) -> &'static str {
        "RequestNegotiation"
    }
}

impl HTTPConstantTrait for RequestNegotiation {
    fn http_kind(&self) -> &'static str {
        "negotiation"
    }
}

impl RequestConstantTrait for RequestNegotiation {
    fn request_kind(&self) -> &'static str {
        "negotiation"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_accept_headers() {
        assert_eq!(RequestNegotiation::ACCEPT, "accept");
        assert_eq!(RequestNegotiation::ACCEPT_ENCODING, "accept-encoding");
        assert_eq!(RequestNegotiation::ACCEPT_LANGUAGE, "accept-language");
        assert_eq!(RequestNegotiation::ACCEPT_CHARSET, "accept-charset");
    }
}
