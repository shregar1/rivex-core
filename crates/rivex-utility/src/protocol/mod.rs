//! Protocol abstractions for the Rivex workspace.
//!
//! Each subfolder defines the abstract interface for one
//! transport / wire protocol. Concrete implementations live in
//! the `rivex-protocols` crate and implement these traits.
//!
//! Each protocol has its own `request/` and `response/`
//! subfolders with its own component abstractions
//! (method/uri/version/header/body/extension on the request
//! side; status/version/header/body/extension on the response
//! side).

pub mod abstraction;
pub mod graphql;
pub mod grpc;
pub mod http1;
pub mod http2;
pub mod mqtt;
pub mod quic;
pub mod socketio;
pub mod sse;
pub mod webrtc;
pub mod webtransport;
pub mod websocket;

pub use abstraction::ProtocolTrait;
pub use graphql::GraphQLProtocolTrait;
pub use grpc::GRPCProtocolTrait;
pub use http1::HTTP1ProtocolTrait;
pub use http2::HTTP2ProtocolTrait;
pub use mqtt::MQTTProtocolTrait;
pub use quic::QUICProtocolTrait;
pub use socketio::SocketIOProtocolTrait;
pub use sse::SSEProtocolTrait;
pub use webrtc::WebRTCProtocolTrait;
pub use webtransport::WebTransportProtocolTrait;
pub use websocket::WebSocketProtocolTrait;
