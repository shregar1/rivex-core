pub mod abstraction;
pub mod code;
pub mod description;
pub mod label;
pub mod message;

pub use abstraction::GRPCExceptionConstantTrait;
pub use code::GRPCExceptionCode;
pub use description::GRPCExceptionDescription;
pub use label::GRPCExceptionLabel;
pub use message::GRPCExceptionMessage;

use crate::protocol::abstraction::impl_protocol_constant;

impl_protocol_constant!("grpc";
    GRPCExceptionCode, GRPCExceptionDescription, GRPCExceptionLabel, GRPCExceptionMessage,
);
