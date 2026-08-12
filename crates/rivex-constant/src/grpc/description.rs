use crate::abstraction::ConstantTrait;

use super::abstraction::GrpcConstantTrait;

pub struct GrpcDescription;

impl GrpcDescription {
    pub const UNARY: &str = "Single request, single response — the simplest RPC pattern.";
    pub const SERVER_STREAMING: &str = "Single request, server streams multiple responses.";
    pub const CLIENT_STREAMING: &str = "Client streams multiple requests, server returns a single response.";
    pub const BIDI_STREAMING: &str = "Both client and server stream messages in both directions.";
    pub const PROTOBUF: &str = "Wire format used to encode gRPC request and response messages.";
}

impl ConstantTrait for GrpcDescription {
    fn kind(&self) -> &'static str {
        "GrpcDescription"
    }
}

impl GrpcConstantTrait for GrpcDescription {
    fn grpc_kind(&self) -> &'static str {
        "description"
    }
}
