use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

use super::abstraction::DbExceptionConstantTrait;
use super::super::abstraction::ExceptionConstantTrait;

pub struct DbExceptionDescription;

impl DbExceptionDescription {
    pub const CONNECTION: &str =
        "The database driver could not establish a connection to the database server.";
    pub const QUERY: &str =
        "The database server reported an error while executing a query.";
    pub const TIMEOUT: &str =
        "A database operation did not complete within the configured timeout.";
    pub const INTEGRITY: &str =
        "An INSERT, UPDATE, or DELETE violated an integrity constraint such as a foreign key.";
    pub const DUPLICATE: &str =
        "An INSERT or UPDATE attempted to create a row that duplicates an existing unique key.";
}

impl ConstantTrait for DbExceptionDescription {
    fn kind(&self) -> &'static str {
        "DbExceptionDescription"
    }
}

impl HTTPConstantTrait for DbExceptionDescription {
    fn http_kind(&self) -> &'static str {
        "exception"
    }
}

impl ExceptionConstantTrait for DbExceptionDescription {
    fn exception_kind(&self) -> &'static str {
        "db"
    }
}

impl DbExceptionConstantTrait for DbExceptionDescription {
    fn db_exception_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_descriptions() {
        assert!(!DbExceptionDescription::CONNECTION.is_empty());
        assert!(!DbExceptionDescription::INTEGRITY.is_empty());
    }
}
