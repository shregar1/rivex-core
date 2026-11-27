//! webtransport response header.


use super::abstraction::ResponseTrait;
use crate::protocol::ProtocolTrait;
use crate::protocol::response::{
    Header as GenericHeader, ResponseHeaderTrait as GenericHeaderTrait,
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

impl ResponseTrait for Header {
    fn response_kind(&self) -> &'static str {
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
