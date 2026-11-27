//! Protocol-layer constant traits, defaults and statuses.
//!
//! Groups the wire protocols supported by the framework: gRPC, HTTP,
//! QUIC, WebRTC, WebSocket and GraphQL. Every constant type in these
//! modules implements [`ProtocolConstantTrait`].

pub mod abstraction;
pub mod graphql;
pub mod grpc;
pub mod http;
pub mod quic;
pub mod webrtc;
pub mod websocket;

pub use abstraction::ProtocolConstantTrait;