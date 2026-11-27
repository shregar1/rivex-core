pub mod abstraction;
pub mod default;
pub mod description;
pub mod method;
pub mod request;
pub mod response;
pub mod status;

pub use abstraction::GRPCConstantTrait;
pub use default::GRPCDefault;
pub use description::GRPCDescription;
pub use method::GRPCMethod;
pub use request::abstraction::GRPCRequestConstantTrait;
pub use request::entity::GRPCRequestEntity;
pub use request::header::GRPCRequestHeader;
pub use response::abstraction::GRPCResponseConstantTrait;
pub use response::entity::GRPCResponseEntity;
pub use response::header::GRPCResponseHeader;
pub use status::abstraction::GRPCStatusConstantTrait;
pub use status::code::GRPCStatusCode;
pub use status::description::GRPCStatusDescription;
pub use status::label::GRPCStatusLabel;

use crate::protocol::abstraction::impl_protocol_constant;

impl_protocol_constant!("grpc";
    GRPCDefault, GRPCDescription, GRPCMethod, GRPCRequestEntity, GRPCRequestHeader,
    GRPCResponseEntity, GRPCResponseHeader, GRPCStatusCode, GRPCStatusDescription,
    GRPCStatusLabel,
);
