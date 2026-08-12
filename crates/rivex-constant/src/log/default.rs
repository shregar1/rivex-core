use crate::abstraction::ConstantTrait;

use super::abstraction::LogConstantTrait;

pub struct LogDefault;

impl LogDefault {
    pub const LEVEL: &str = "info";
    pub const FORMAT: &str = "compact";
}

impl ConstantTrait for LogDefault {
    fn kind(&self) -> &'static str {
        "LogDefault"
    }
}

impl LogConstantTrait for LogDefault {
    fn log_kind(&self) -> &'static str {
        "default"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_defaults() {
        assert_eq!(LogDefault::LEVEL, "info");
        assert_eq!(LogDefault::FORMAT, "compact");
    }
}
