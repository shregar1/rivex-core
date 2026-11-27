use crate::abstraction::ConstantTrait;

use super::super::super::abstraction::HTTPConstantTrait;
use super::abstraction::RequestStatusConstantTrait;
use super::super::abstraction::RequestConstantTrait;

pub struct RequestStatusLabel;

impl RequestStatusLabel {
    pub const REASON_CONTINUE: &str = "Continue";
    pub const REASON_SWITCHING_PROTOCOLS: &str = "Switching Protocols";
    pub const REASON_PROCESSING: &str = "Processing";
    pub const REASON_EARLY_HINTS: &str = "Early Hints";
}

pub fn label_for_code(code: u16) -> &'static str {
    match code {
        100 => RequestStatusLabel::REASON_CONTINUE,
        101 => RequestStatusLabel::REASON_SWITCHING_PROTOCOLS,
        102 => RequestStatusLabel::REASON_PROCESSING,
        103 => RequestStatusLabel::REASON_EARLY_HINTS,
        _ => "",
    }
}

impl ConstantTrait for RequestStatusLabel {
    fn kind(&self) -> &'static str {
        "RequestStatusLabel"
    }
}

impl HTTPConstantTrait for RequestStatusLabel {
    fn http_kind(&self) -> &'static str {
        "status"
    }
}

impl RequestConstantTrait for RequestStatusLabel {
    fn request_kind(&self) -> &'static str {
        "status"
    }
}

impl RequestStatusConstantTrait for RequestStatusLabel {
    fn status_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_label_known() {
        assert_eq!(label_for_code(100), "Continue");
        assert_eq!(label_for_code(101), "Switching Protocols");
        assert_eq!(label_for_code(103), "Early Hints");
    }

    #[test]
    fn test_label_unknown() {
        assert_eq!(label_for_code(200), "");
        assert_eq!(label_for_code(999), "");
    }
}
