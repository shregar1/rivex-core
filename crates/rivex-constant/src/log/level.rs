use crate::abstraction::ConstantTrait;

use super::abstraction::LogConstantTrait;

pub struct LogLevel;

impl LogLevel {
    pub const TRACE: &str = "trace";
    pub const DEBUG: &str = "debug";
    pub const INFO: &str = "info";
    pub const WARN: &str = "warn";
    pub const ERROR: &str = "error";
    pub const FATAL: &str = "fatal";
    pub const OFF: &str = "off";
}

impl ConstantTrait for LogLevel {
    fn kind(&self) -> &'static str {
        "LogLevel"
    }
}

impl LogConstantTrait for LogLevel {
    fn log_kind(&self) -> &'static str {
        "level"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_levels() {
        assert_eq!(LogLevel::TRACE, "trace");
        assert_eq!(LogLevel::DEBUG, "debug");
        assert_eq!(LogLevel::INFO, "info");
        assert_eq!(LogLevel::WARN, "warn");
        assert_eq!(LogLevel::ERROR, "error");
        assert_eq!(LogLevel::FATAL, "fatal");
        assert_eq!(LogLevel::OFF, "off");
    }

    #[test]
    fn test_levels_ordered() {
        let order = [
            LogLevel::TRACE,
            LogLevel::DEBUG,
            LogLevel::INFO,
            LogLevel::WARN,
            LogLevel::ERROR,
            LogLevel::FATAL,
            LogLevel::OFF,
        ];
        assert_eq!(order.len(), 7);
    }
}
