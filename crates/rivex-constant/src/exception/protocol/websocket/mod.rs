pub mod abstraction;
pub mod code;
pub mod description;
pub mod label;
pub mod message;

pub use abstraction::WebSocketExceptionConstantTrait;
pub use code::WebSocketExceptionCode;
pub use description::WebSocketExceptionDescription;
pub use label::WebSocketExceptionLabel;
pub use message::WebSocketExceptionMessage;

use crate::protocol::abstraction::impl_protocol_constant;

impl_protocol_constant!("websocket";
    WebSocketExceptionCode, WebSocketExceptionDescription, WebSocketExceptionLabel,
    WebSocketExceptionMessage,
);
