pub mod abstraction;
pub mod default;
pub mod description;
pub mod method;
pub mod request;
pub mod response;
pub mod status;

pub use abstraction::QuicConstantTrait;
pub use default::QuicDefault;
pub use description::QuicDescription;
pub use method::QuicMethod;
pub use request::abstraction::QuicRequestConstantTrait;
pub use request::entity::QuicRequestEntity;
pub use request::header::QuicRequestHeader;
pub use response::abstraction::QuicResponseConstantTrait;
pub use response::entity::QuicResponseEntity;
pub use response::header::QuicResponseHeader;
pub use status::abstraction::QuicStatusConstantTrait;
pub use status::code::QuicStatusCode;
pub use status::description::QuicStatusDescription;
pub use status::label::QuicStatusLabel;

use crate::protocol::abstraction::impl_protocol_constant;

impl_protocol_constant!("quic";
    QuicDefault, QuicDescription, QuicMethod, QuicRequestEntity, QuicRequestHeader,
    QuicResponseEntity, QuicResponseHeader, QuicStatusCode, QuicStatusDescription,
    QuicStatusLabel,
);
