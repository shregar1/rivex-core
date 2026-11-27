//! Socket.IO protocol abstraction.

use super::super::ProtocolTrait;

/// Trait for Socket.IO server / namespace components.
pub trait SocketIOProtocolTrait: ProtocolTrait {
    /// Identifies the Socket.IO variant (`server`, `namespace`,
    /// `room`).
    fn socketio_kind(&self) -> &'static str;
}
