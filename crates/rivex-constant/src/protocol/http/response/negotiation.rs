use crate::abstraction::ConstantTrait;

pub struct ResponseNegotiation;

impl ResponseNegotiation {

    pub const VARY: &str = "vary";
}

impl ConstantTrait for ResponseNegotiation {
    fn kind(&self) -> &'static str {
        "ResponseNegotiation"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_negotiation() {
        assert_eq!(ResponseNegotiation::VARY, "vary");
    }
}
