//! # rivex-protocols
//!
//! Enterprise protocols & web standards adapters for Rivex:
//! - GraphQL (`GraphQLServer`)
//! - gRPC-Web (`GrpcWebHandler`)
//! - MQTT over WebSocket (`MqttWsBridge`)
//! - Socket.IO (`SocketIoServer`)
//! - WebRTC Signaling (`WebRtcSignaling`)
//! - WebTransport (`WebTransportServer`)

pub mod graphql;
pub mod grpc_web;
pub mod mqtt;
pub mod socketio;
pub mod webrtc;
pub mod webtransport;

pub use graphql::{GraphQLRequest, GraphQLResponse, GraphQLServer};
pub use grpc_web::GrpcWebHandler;
pub use mqtt::{MqttMessage, MqttWsBridge};
pub use socketio::{SocketIoPacket, SocketIoServer};
pub use webrtc::{SignalMessage, WebRtcSignaling};
pub use webtransport::{WebTransportDatagram, WebTransportServer};
