use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::DbExceptionConstantTrait;
use super::super::abstraction::ExceptionConstantTrait;

pub struct DbExceptionLabel;

impl DbExceptionLabel {
    pub const CONNECTION: &str = "Database Connection Failed";
    pub const QUERY: &str = "Database Query Failed";
    pub const TIMEOUT: &str = "Database Timeout";
    pub const INTEGRITY: &str = "Database Integrity Violation";
    pub const DUPLICATE: &str = "Duplicate Key";
}

impl ConstantTrait for DbExceptionLabel {
    fn kind(&self) -> &'static str {
        "DbExceptionLabel"
    }
}

impl HTTPConstantTrait for DbExceptionLabel {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for DbExceptionLabel {
    fn exception_kind(&self) -> &'static str {
        "db"
    }
}

impl DbExceptionConstantTrait for DbExceptionLabel {
    fn db_exception_kind(&self) -> &'static str {
        "label"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_labels() {
        assert_eq!(DbExceptionLabel::CONNECTION, "Database Connection Failed");
        assert_eq!(DbExceptionLabel::DUPLICATE, "Duplicate Key");
    }
}
