//! # rivex-protocols
//!
//! Enterprise protocols & web standards adapters for Rivex:
//! - GraphQL (`GraphQLServer`)
//! - gRPC-Web (`GRPCWebHandler`)
//! - MQTT over WebSocket (`MQTTWsBridge`)
//! - Socket.IO (`SocketIoServer`)
//! - WebRTC Signaling (`WebRTCSignaling`)
//! - WebTransport (`WebTransportServer`)

pub mod graphql;
pub mod grpc_web;
pub mod mqtt;
pub mod socketio;
pub mod webrtc;
pub mod webtransport;

pub use graphql::{GraphQLRequest, GraphQLResponse, GraphQLServer};
pub use grpc_web::GRPCWebHandler;
pub use mqtt::{MQTTMessage, MQTTWsBridge};
pub use socketio::{SocketIoPacket, SocketIoServer};
pub use webrtc::{SignalMessage, WebRTCSignaling};
pub use webtransport::{WebTransportDatagram, WebTransportServer};
