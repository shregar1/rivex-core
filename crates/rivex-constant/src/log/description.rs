use crate::abstraction::ConstantTrait;

use super::abstraction::LogConstantTrait;

pub struct LogDescription;

impl LogDescription {
    pub const TRACE: &str =
        "Fine-grained informational events — most verbose level, useful for diagnosing individual operations step-by-step.";
    pub const DEBUG: &str =
        "Fine-grained informational events useful for debugging an application; less verbose than trace.";
    pub const INFO: &str =
        "Interesting runtime events — start-up, shutdown, configuration or significant state changes.";
    pub const WARN: &str =
        "Potentially harmful situations or use of deprecated APIs that still allow the application to continue.";
    pub const ERROR: &str =
        "Runtime errors or unexpected conditions that do not prevent the application from continuing.";
    pub const FATAL: &str =
        "Severe errors that cause premature termination — the application can no longer function.";
    pub const OFF: &str = "Turns off logging entirely.";
}

impl ConstantTrait for LogDescription {
    fn kind(&self) -> &'static str {
        "LogDescription"
    }
}

impl LogConstantTrait for LogDescription {
    fn log_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!LogDescription::TRACE.is_empty());
        assert!(!LogDescription::INFO.is_empty());
        assert!(!LogDescription::FATAL.is_empty());
        assert!(!LogDescription::OFF.is_empty());
    }
}
