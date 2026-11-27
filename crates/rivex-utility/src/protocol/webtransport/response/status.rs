//! webtransport response status.


use super::abstraction::ResponseTrait;
use crate::protocol::ProtocolTrait;
use crate::protocol::response::{
    Status as GenericStatus, StatusTrait as GenericStatusTrait,
};

/// webtransport-specific status component.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Status(pub GenericStatus);

impl Status {
    /// Wrap a generic instance.
    pub fn new(inner: GenericStatus) -> Self {
        Self(inner)
    }

    /// Access the inner generic instance.
    pub fn inner(&self) -> &GenericStatus {
        &self.0
    }
}

impl ProtocolTrait for Status {
    fn protocol_kind(&self) -> &'static str {
        "webtransport_status"
    }
}

impl ResponseTrait for Status {
    fn response_kind(&self) -> &'static str {
        "status"
    }
}

impl GenericStatusTrait for Status {
    fn status_code(&self) -> u16 {
        self.0.status_code()
    }
    fn reason_phrase(&self) -> &'static str {
        self.0.reason_phrase()
    }
    fn status_class(&self) -> &'static str {
        self.0.status_class()
    }
}
