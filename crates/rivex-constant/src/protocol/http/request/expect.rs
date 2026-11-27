use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;
use super::abstraction::RequestConstantTrait;

pub struct RequestExpect;

impl RequestExpect {
    pub const EXPECT: &str = "expect";
}

impl ConstantTrait for RequestExpect {
    fn kind(&self) -> &'static str {
        "RequestExpect"
    }
}

impl HTTPConstantTrait for RequestExpect {
    fn http_kind(&self) -> &'static str {
        "expect"
    }
}

impl RequestConstantTrait for RequestExpect {
    fn request_kind(&self) -> &'static str {
        "expect"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_expect() {
        assert_eq!(RequestExpect::EXPECT, "expect");
    }
}
