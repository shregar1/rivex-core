use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;
use super::abstraction::RequestConstantTrait;

pub struct RequestCookie;

impl RequestCookie {
    pub const COOKIE: &str = "cookie";
}

impl ConstantTrait for RequestCookie {
    fn kind(&self) -> &'static str {
        "RequestCookie"
    }
}

impl HTTPConstantTrait for RequestCookie {
    fn http_kind(&self) -> &'static str {
        "cookie"
    }
}

impl RequestConstantTrait for RequestCookie {
    fn request_kind(&self) -> &'static str {
        "cookie"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cookie() {
        assert_eq!(RequestCookie::COOKIE, "cookie");
    }
}
