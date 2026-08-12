use crate::abstraction::ConstantTrait;

use crate::http::abstraction::HTTPConstantTrait;

pub struct DbException;

impl DbException {
    pub const CONNECTION: &str = "db_connection_failed";
    pub const QUERY: &str = "db_query_failed";
    pub const TIMEOUT: &str = "db_timeout";
    pub const INTEGRITY: &str = "db_integrity_violation";
    pub const DUPLICATE: &str = "db_duplicate_key";
}

impl ConstantTrait for DbException {
    fn kind(&self) -> &'static str {
        "DbException"
    }
}

impl HTTPConstantTrait for DbException {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

use super::abstraction::ExceptionConstantTrait;

impl ExceptionConstantTrait for DbException {
    fn exception_kind(&self) -> &'static str {
        "db"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_exceptions() {
        assert_eq!(DbException::CONNECTION, "db_connection_failed");
        assert_eq!(DbException::QUERY, "db_query_failed");
        assert_eq!(DbException::TIMEOUT, "db_timeout");
    }
}
