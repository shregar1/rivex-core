use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::DbExceptionConstantTrait;
use super::super::abstraction::ExceptionConstantTrait;

pub struct DbExceptionMessage;

impl DbExceptionMessage {
    pub const CONNECTION: &str = "Could not connect to the database.";
    pub const QUERY: &str = "A database query failed.";
    pub const TIMEOUT: &str = "The database operation timed out.";
    pub const INTEGRITY: &str = "A database integrity constraint was violated.";
    pub const DUPLICATE: &str = "A duplicate key was supplied.";
}

impl ConstantTrait for DbExceptionMessage {
    fn kind(&self) -> &'static str {
        "DbExceptionMessage"
    }
}

impl HTTPConstantTrait for DbExceptionMessage {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for DbExceptionMessage {
    fn exception_kind(&self) -> &'static str {
        "db"
    }
}

impl DbExceptionConstantTrait for DbExceptionMessage {
    fn db_exception_kind(&self) -> &'static str {
        "message"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_messages() {
        assert!(!DbExceptionMessage::CONNECTION.is_empty());
        assert!(!DbExceptionMessage::QUERY.is_empty());
    }
}
