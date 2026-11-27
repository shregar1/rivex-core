use crate::abstraction::ConstantTrait;

use super::super::abstraction::HTTPConstantTrait;
use super::abstraction::RequestConstantTrait;

pub struct RequestRange;

impl RequestRange {
    pub const RANGE: &str = "range";
}

impl ConstantTrait for RequestRange {
    fn kind(&self) -> &'static str {
        "RequestRange"
    }
}

impl HTTPConstantTrait for RequestRange {
    fn http_kind(&self) -> &'static str {
        "range"
    }
}

impl RequestConstantTrait for RequestRange {
    fn request_kind(&self) -> &'static str {
        "range"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_range() {
        assert_eq!(RequestRange::RANGE, "range");
    }
}
