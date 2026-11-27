pub mod abstraction;
pub mod db;
pub mod header;
pub mod http;
pub mod miscellaneous;

pub use abstraction::MessageConstantTrait;
pub use db::DbMessage;
pub use header::HeaderMessage;
pub use http::HTTPMessage;
pub use miscellaneous::MiscellaneousMessage;

use crate::protocol::abstraction::impl_protocol_constant;

impl_protocol_constant!("http";
    DbMessage, HeaderMessage, HTTPMessage, MiscellaneousMessage,
);
