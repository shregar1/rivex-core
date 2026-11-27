pub mod abstraction;
pub mod code;
pub mod description;
pub mod label;
pub mod message;

pub use abstraction::WebRTCExceptionConstantTrait;
pub use code::WebRTCExceptionCode;
pub use description::WebRTCExceptionDescription;
pub use label::WebRTCExceptionLabel;
pub use message::WebRTCExceptionMessage;

use crate::protocol::abstraction::impl_protocol_constant;

impl_protocol_constant!("webrtc";
    WebRTCExceptionCode, WebRTCExceptionDescription, WebRTCExceptionLabel, WebRTCExceptionMessage,
);
