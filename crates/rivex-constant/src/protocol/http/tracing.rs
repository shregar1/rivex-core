use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;
use super::request::header::RequestHeader;

pub struct TracingHeader;

impl TracingHeader {
    pub const TRACEPARENT: &str = "traceparent";
    pub const TRACESTATE: &str = "tracestate";
    pub const BAGGAGE: &str = "baggage";
    pub const X_REQUEST_ID: &str = RequestHeader::X_REQUEST_ID;

    pub const TRACEPARENT_VERSION: &str = "00";
    pub const TRACE_FLAGS_SAMPLED: &str = "01";
    pub const TRACE_FLAGS_NOT_SAMPLED: &str = "00";
}

impl ConstantTrait for TracingHeader {
    fn kind(&self) -> &'static str {
        "TracingHeader"
    }
}

impl HTTPConstantTrait for TracingHeader {
    fn http_kind(&self) -> &'static str {
        "tracing"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tracing_headers() {
        assert_eq!(TracingHeader::TRACEPARENT, "traceparent");
        assert_eq!(TracingHeader::TRACESTATE, "tracestate");
        assert_eq!(TracingHeader::BAGGAGE, "baggage");
        assert_eq!(TracingHeader::X_REQUEST_ID, RequestHeader::X_REQUEST_ID);
    }

    #[test]
    fn test_trace_flags() {
        assert_eq!(TracingHeader::TRACEPARENT_VERSION, "00");
        assert_eq!(TracingHeader::TRACE_FLAGS_SAMPLED, "01");
        assert_eq!(TracingHeader::TRACE_FLAGS_NOT_SAMPLED, "00");
    }
}