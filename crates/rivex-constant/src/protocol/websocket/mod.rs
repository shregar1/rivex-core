pub mod abstraction;
pub mod default;
pub mod description;
pub mod frame;
pub mod method;
pub mod request;
pub mod response;
pub mod status;

pub use abstraction::WebSocketConstantTrait;
pub use default::WebSocketDefault;
pub use description::WebSocketDescription;
pub use frame::close::abstraction::WebSocketCloseConstantTrait;
pub use frame::close::code::WebSocketCloseCode;
pub use frame::close::description::WebSocketCloseDescription;
pub use frame::close::labels::{close_label_for_code, WebSocketCloseLabel};
pub use frame::op::abstraction::WebSocketOpenConstantTrait;
pub use frame::op::code::WebSocketOpcode;
pub use frame::op::description::WebSocketOpcodeDescription;
pub use frame::op::label::{label_for_opcode, WebSocketOpcodeLabel};
pub use method::WebSocketMethod;
pub use request::abstraction::WebSocketRequestConstantTrait;
pub use request::header::WebSocketRequestHeader;
pub use response::abstraction::WebSocketResponseConstantTrait;
pub use response::header::WebSocketResponseHeader;
pub use status::abstraction::WebSocketStatusConstantTrait;
pub use status::code::WebSocketStatusCode;
pub use status::description::WebSocketStatusDescription;
pub use status::label::{ws_status_label_for_code, WebSocketStatusLabel};

use crate::protocol::abstraction::impl_protocol_constant;

impl_protocol_constant!("websocket";
    WebSocketCloseCode, WebSocketCloseDescription, WebSocketCloseLabel,
    WebSocketDefault, WebSocketDescription, WebSocketMethod, WebSocketOpcode,
    WebSocketOpcodeDescription, WebSocketOpcodeLabel, WebSocketRequestHeader,
    WebSocketResponseHeader, WebSocketStatusCode, WebSocketStatusDescription,
    WebSocketStatusLabel,
);
