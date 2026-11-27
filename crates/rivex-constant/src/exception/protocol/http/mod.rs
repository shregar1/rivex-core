pub mod abstraction;
pub mod code;
pub mod description;
pub mod label;
pub mod message;

pub use abstraction::HTTPExceptionConstantTrait;
pub use code::HTTPExceptionCode;
pub use description::HTTPExceptionDescription;
pub use label::HTTPExceptionLabel;
pub use message::HTTPExceptionMessage;

use crate::protocol::abstraction::impl_protocol_constant;

impl_protocol_constant!("http";
    HTTPExceptionCode, HTTPExceptionDescription, HTTPExceptionLabel, HTTPExceptionMessage,
);
