//! Protocol-level constant trait interfaces and abstractions.

use crate::abstraction::ConstantTrait;

/// Trait for protocol-layer constants.
///
/// Extends [`ConstantTrait`] to mark a type as belonging to a wire
/// protocol, and exposes a `protocol` identifying the protocol the
/// constant belongs to (grpc, http, quic, webrtc, websocket,
/// graphql, ...).
pub trait ProtocolConstantTrait: ConstantTrait {
    fn protocol(&self) -> &'static str;
}

/// Implements [`ProtocolConstantTrait`] for a list of constant types
/// belonging to a single protocol.
macro_rules! impl_protocol_constant {
    ($proto:literal; $($ty:ty),+ $(,)?) => {
        $(
            impl crate::protocol::abstraction::ProtocolConstantTrait for $ty {
                fn protocol(&self) -> &'static str {
                    $proto
                }
            }
        )+
    };
}

pub(crate) use impl_protocol_constant;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::graphql::GraphQlMethod;
    use crate::protocol::grpc::GRPCMethod;
    use crate::protocol::http::chunk::Chunk;
    use crate::protocol::http::request::RequestMethod;
    use crate::protocol::quic::QuicMethod;
    use crate::protocol::webrtc::WebRTCMethod;
    use crate::protocol::websocket::WebSocketMethod;

    fn assert_protocol<T: ProtocolConstantTrait>(constant: &T, expected: &'static str) {
        assert_eq!(constant.protocol(), expected);
    }

    #[test]
    fn test_protocol_constant_trait_per_protocol() {
        assert_protocol(&GraphQlMethod, "graphql");
        assert_protocol(&GRPCMethod, "grpc");
        assert_protocol(&Chunk, "http");
        assert_protocol(&RequestMethod, "http");
        assert_protocol(&QuicMethod, "quic");
        assert_protocol(&WebRTCMethod, "webrtc");
        assert_protocol(&WebSocketMethod, "websocket");
    }

    #[test]
    fn test_exception_and_message_are_http() {
        use crate::exception::DbExceptionCode;
        use crate::message::DbMessage;

        assert_protocol(&DbExceptionCode, "http");
        assert_protocol(&DbMessage, "http");
    }
}