use crate::abstraction::ConstantTrait;

use crate::protocol::http::abstraction::HTTPConstantTrait;

pub struct DbMessage;

impl DbMessage {
    pub const CONNECTION: &str = "Could not connect to the database.";
    pub const QUERY: &str = "A database query failed.";
    pub const TIMEOUT: &str = "The database operation timed out.";
    pub const INTEGRITY: &str = "A database integrity constraint was violated.";
    pub const DUPLICATE: &str = "A duplicate key was supplied.";
}

impl ConstantTrait for DbMessage {
    fn kind(&self) -> &'static str {
        "DbMessage"
    }
}

impl HTTPConstantTrait for DbMessage {
    fn http_kind(&self) -> &'static str {
        "message"
    }
}

use super::abstraction::MessageConstantTrait;

impl MessageConstantTrait for DbMessage {
    fn message_kind(&self) -> &'static str {
        "db"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_db_messages() {
        assert!(!DbMessage::CONNECTION.is_empty());
        assert!(!DbMessage::QUERY.is_empty());
        assert!(!DbMessage::DUPLICATE.is_empty());
    }
}
