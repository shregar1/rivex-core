//! webtransport request header.


use super::abstraction::RequestTrait;
use crate::protocol::ProtocolTrait;
use crate::protocol::request::{
    Header as GenericHeader, RequestHeaderTrait as GenericHeaderTrait,
};

/// webtransport-specific header component.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Header(pub GenericHeader);

impl Header {
    /// Wrap a generic instance.
    pub fn new(inner: GenericHeader) -> Self {
        Self(inner)
    }

    /// Access the inner generic instance.
    pub fn inner(&self) -> &GenericHeader {
        &self.0
    }
}

impl ProtocolTrait for Header {
    fn protocol_kind(&self) -> &'static str {
        "webtransport_header"
    }
}

impl RequestTrait for Header {
    fn request_kind(&self) -> &'static str {
        "header"
    }
}

impl GenericHeaderTrait for Header {
    fn header_name(&self) -> &str {
        self.0.header_name()
    }
    fn header_value(&self) -> &str {
        self.0.header_value()
    }
}
