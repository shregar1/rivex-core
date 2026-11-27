use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::DbExceptionConstantTrait;
use super::super::abstraction::ExceptionConstantTrait;

pub struct DbExceptionCode;

impl DbExceptionCode {
    pub const CONNECTION: &str = "db_connection_failed";
    pub const QUERY: &str = "db_query_failed";
    pub const TIMEOUT: &str = "db_timeout";
    pub const INTEGRITY: &str = "db_integrity_violation";
    pub const DUPLICATE: &str = "db_duplicate_key";
}

impl ConstantTrait for DbExceptionCode {
    fn kind(&self) -> &'static str {
        "DbExceptionCode"
    }
}

impl HTTPConstantTrait for DbExceptionCode {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for DbExceptionCode {
    fn exception_kind(&self) -> &'static str {
        "db"
    }
}

impl DbExceptionConstantTrait for DbExceptionCode {
    fn db_exception_kind(&self) -> &'static str {
        "code"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_exceptions() {
        assert_eq!(DbExceptionCode::CONNECTION, "db_connection_failed");
        assert_eq!(DbExceptionCode::QUERY, "db_query_failed");
        assert_eq!(DbExceptionCode::TIMEOUT, "db_timeout");
    }
}
