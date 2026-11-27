//! WebSocket exception constant trait interfaces and abstractions.

use crate::exception::abstraction::ExceptionConstantTrait;
use crate::protocol::websocket::abstraction::WebSocketConstantTrait;

/// Trait for WebSocket exception constants.
///
/// Exposes a `ws_exception_kind` identifying the role of the
/// constant (code, label, description, message, ...).
pub trait WebSocketExceptionConstantTrait: ExceptionConstantTrait + WebSocketConstantTrait {
    fn ws_exception_kind(&self) -> &'static str;
}