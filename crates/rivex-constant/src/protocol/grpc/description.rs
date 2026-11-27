use crate::abstraction::ConstantTrait;

use super::abstraction::GRPCConstantTrait;

pub struct GRPCDescription;

impl GRPCDescription {
    pub const UNARY: &str = "Single request, single response — the simplest RPC pattern.";
    pub const SERVER_STREAMING: &str = "Single request, server streams multiple responses.";
    pub const CLIENT_STREAMING: &str = "Client streams multiple requests, server returns a single response.";
    pub const BIDI_STREAMING: &str = "Both client and server stream messages in both directions.";
    pub const PROTOBUF: &str = "Wire format used to encode gRPC request and response messages.";
}

impl ConstantTrait for GRPCDescription {
    fn kind(&self) -> &'static str {
        "GRPCDescription"
    }
}

impl GRPCConstantTrait for GRPCDescription {
    fn grpc_kind(&self) -> &'static str {
        "description"
    }
}
