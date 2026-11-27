pub mod abstraction;
pub mod default;
pub mod description;
pub mod method;
pub mod request;
pub mod response;
pub mod status;

pub use abstraction::WebRTCConstantTrait;
pub use default::WebRTCDefault;
pub use description::WebRTCDescription;
pub use method::WebRTCMethod;
pub use request::abstraction::WebRTCRequestConstantTrait;
pub use request::entity::WebRTCRequestEntity;
pub use request::header::WebRTCRequestHeader;
pub use response::abstraction::WebRTCResponseConstantTrait;
pub use response::entity::WebRTCResponseEntity;
pub use response::header::WebRTCResponseHeader;
pub use status::abstraction::WebRTCStatusConstantTrait;
pub use status::code::WebRTCStatusCode;
pub use status::description::WebRTCStatusDescription;
pub use status::label::WebRTCStatusLabel;

use crate::protocol::abstraction::impl_protocol_constant;

impl_protocol_constant!("webrtc";
    WebRTCDefault, WebRTCDescription, WebRTCMethod, WebRTCRequestEntity,
    WebRTCRequestHeader, WebRTCResponseEntity, WebRTCResponseHeader, WebRTCStatusCode,
    WebRTCStatusDescription, WebRTCStatusLabel,
);
