pub mod abstraction;
pub mod code;
pub mod description;
pub mod label;
pub mod message;

pub use abstraction::QuicExceptionConstantTrait;
pub use code::QuicExceptionCode;
pub use description::QuicExceptionDescription;
pub use label::QuicExceptionLabel;
pub use message::QuicExceptionMessage;

use crate::protocol::abstraction::impl_protocol_constant;

impl_protocol_constant!("quic";
    QuicExceptionCode, QuicExceptionDescription, QuicExceptionLabel, QuicExceptionMessage,
);
