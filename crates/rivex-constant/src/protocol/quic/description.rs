use crate::abstraction::ConstantTrait;

use super::abstraction::QuicConstantTrait;

pub struct QuicDescription;

impl QuicDescription {
    pub const STREAM: &str = "Reliable ordered bidirectional byte stream between peers.";
    pub const DATAGRAM: &str = "Unreliable datagram service for low-latency small messages.";
    pub const HANDSHAKE: &str = "Cryptographic handshake combining TLS 1.3 with QUIC transport parameters.";
    pub const INITIAL: &str = "First packet sent by a client to start a connection.";
    pub const RETRY: &str = "Server-issued packet that proves the client's source address.";
    pub const ALPN: &str = "ALPN — Application-Layer Protocol Negotiation used during the QUIC handshake.";
}

impl ConstantTrait for QuicDescription {
    fn kind(&self) -> &'static str {
        "QuicDescription"
    }
}

impl QuicConstantTrait for QuicDescription {
    fn quic_kind(&self) -> &'static str {
        "description"
    }
}
