use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::HTTPConstantTrait;
use super::abstraction::RequestStatusConstantTrait;
use super::super::abstraction::RequestConstantTrait;

pub struct RequestStatusCode;

impl RequestStatusCode {
    pub const CONTINUE: u16 = 100;
    pub const SWITCHING_PROTOCOLS: u16 = 101;
    pub const PROCESSING: u16 = 102;
    pub const EARLY_HINTS: u16 = 103;
}

impl ConstantTrait for RequestStatusCode {
    fn kind(&self) -> &'static str {
        "RequestStatusCode"
    }
}

impl HTTPConstantTrait for RequestStatusCode {
    fn http_kind(&self) -> &'static str {
        "status"
    }
}

impl RequestConstantTrait for RequestStatusCode {
    fn request_kind(&self) -> &'static str {
        "status"
    }
}

impl RequestStatusConstantTrait for RequestStatusCode {
    fn status_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_informational_codes() {
        assert_eq!(RequestStatusCode::CONTINUE, 100);
        assert_eq!(RequestStatusCode::SWITCHING_PROTOCOLS, 101);
        assert_eq!(RequestStatusCode::PROCESSING, 102);
        assert_eq!(RequestStatusCode::EARLY_HINTS, 103);
    }
}
