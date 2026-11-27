use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;
use super::abstraction::RequestConstantTrait;

pub struct RequestConditional;

impl RequestConditional {
    pub const IF_MATCH: &str = "if-match";
    pub const IF_NONE_MATCH: &str = "if-none-match";
    pub const IF_MODIFIED_SINCE: &str = "if-modified-since";
    pub const IF_UNMODIFIED_SINCE: &str = "if-unmodified-since";
    pub const IF_RANGE: &str = "if-range";
}

impl ConstantTrait for RequestConditional {
    fn kind(&self) -> &'static str {
        "RequestConditional"
    }
}

impl HTTPConstantTrait for RequestConditional {
    fn http_kind(&self) -> &'static str {
        "conditional"
    }
}

impl RequestConstantTrait for RequestConditional {
    fn request_kind(&self) -> &'static str {
        "conditional"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conditional_headers() {
        assert_eq!(RequestConditional::IF_MATCH, "if-match");
        assert_eq!(RequestConditional::IF_NONE_MATCH, "if-none-match");
        assert_eq!(RequestConditional::IF_MODIFIED_SINCE, "if-modified-since");
        assert_eq!(RequestConditional::IF_UNMODIFIED_SINCE, "if-unmodified-since");
        assert_eq!(RequestConditional::IF_RANGE, "if-range");
    }
}
