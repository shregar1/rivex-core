pub mod abstraction;
pub mod db;
pub mod header;
pub mod miscellaneous;
pub mod protocol;

pub use abstraction::{classify, ExceptionCategory, ExceptionConstantTrait};
pub use db::abstraction::DbExceptionConstantTrait;
pub use db::code::DbExceptionCode;
pub use db::description::DbExceptionDescription;
pub use db::label::DbExceptionLabel;
pub use db::message::DbExceptionMessage;
pub use header::abstraction::HeaderExceptionConstantTrait;
pub use header::code::HeaderExceptionCode;
pub use header::description::HeaderExceptionDescription;
pub use header::label::HeaderExceptionLabel;
pub use header::message::HeaderExceptionMessage;
pub use miscellaneous::abstraction::MiscellaneousExceptionConstantTrait;
pub use miscellaneous::code::MiscellaneousExceptionCode;
pub use miscellaneous::description::MiscellaneousExceptionDescription;
pub use miscellaneous::label::MiscellaneousExceptionLabel;
pub use miscellaneous::message::MiscellaneousExceptionMessage;
pub use protocol::graphql::abstraction::GraphQlExceptionConstantTrait;
pub use protocol::graphql::code::GraphQlExceptionCode;
pub use protocol::graphql::description::GraphQlExceptionDescription;
pub use protocol::graphql::label::GraphQlExceptionLabel;
pub use protocol::graphql::message::GraphQlExceptionMessage;
pub use protocol::grpc::abstraction::GRPCExceptionConstantTrait;
pub use protocol::grpc::code::GRPCExceptionCode;
pub use protocol::grpc::description::GRPCExceptionDescription;
pub use protocol::grpc::label::GRPCExceptionLabel;
pub use protocol::grpc::message::GRPCExceptionMessage;
pub use protocol::http::abstraction::HTTPExceptionConstantTrait;
pub use protocol::http::code::HTTPExceptionCode;
pub use protocol::http::description::HTTPExceptionDescription;
pub use protocol::http::label::HTTPExceptionLabel;
pub use protocol::http::message::HTTPExceptionMessage;
pub use protocol::quic::abstraction::QuicExceptionConstantTrait;
pub use protocol::quic::code::QuicExceptionCode;
pub use protocol::quic::description::QuicExceptionDescription;
pub use protocol::quic::label::QuicExceptionLabel;
pub use protocol::quic::message::QuicExceptionMessage;
pub use protocol::webrtc::abstraction::WebRTCExceptionConstantTrait;
pub use protocol::webrtc::code::WebRTCExceptionCode;
pub use protocol::webrtc::description::WebRTCExceptionDescription;
pub use protocol::webrtc::label::WebRTCExceptionLabel;
pub use protocol::webrtc::message::WebRTCExceptionMessage;
pub use protocol::websocket::abstraction::WebSocketExceptionConstantTrait;
pub use protocol::websocket::code::WebSocketExceptionCode;
pub use protocol::websocket::description::WebSocketExceptionDescription;
pub use protocol::websocket::label::WebSocketExceptionLabel;
pub use protocol::websocket::message::WebSocketExceptionMessage;

use crate::protocol::abstraction::impl_protocol_constant;

impl_protocol_constant!("http";
    DbExceptionCode, DbExceptionDescription, DbExceptionLabel, DbExceptionMessage,
    HeaderExceptionCode, HeaderExceptionDescription, HeaderExceptionLabel, HeaderExceptionMessage,
    MiscellaneousExceptionCode, MiscellaneousExceptionDescription, MiscellaneousExceptionLabel,
    MiscellaneousExceptionMessage,
);
