use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;

pub struct Preference;

impl Preference {
    pub const PREFER: &str = "prefer";
    pub const PREFERENCE_APPLIED: &str = "preference-applied";

    pub const RETURN_MINIMAL: &str = "return=minimal";
    pub const RETURN_REPRESENTATION: &str = "return=representation";
    pub const RESPOND_ASYNC: &str = "respond-async";
    pub const WAIT: &str = "wait";
    pub const HANDLING_STRICT: &str = "handling=strict";
    pub const HANDLING_LENIENT: &str = "handling=lenient";
}

impl ConstantTrait for Preference {
    fn kind(&self) -> &'static str {
        "Preference"
    }
}

impl HTTPConstantTrait for Preference {
    fn http_kind(&self) -> &'static str {
        "preference"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_preference_headers() {
        assert_eq!(Preference::PREFER, "prefer");
        assert_eq!(Preference::PREFERENCE_APPLIED, "preference-applied");
    }

    #[test]
    fn test_preference_values() {
        assert_eq!(Preference::RETURN_MINIMAL, "return=minimal");
        assert_eq!(Preference::RETURN_REPRESENTATION, "return=representation");
        assert_eq!(Preference::RESPOND_ASYNC, "respond-async");
        assert_eq!(Preference::WAIT, "wait");
    }
}