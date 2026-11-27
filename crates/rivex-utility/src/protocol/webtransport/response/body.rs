//! webtransport response body.


use super::abstraction::ResponseTrait;
use crate::protocol::ProtocolTrait;
use crate::protocol::response::{
    Body as GenericBody, ResponseBodyTrait as GenericBodyTrait,
};

/// webtransport-specific body component.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Body(pub GenericBody);

impl Body {
    /// Wrap a generic instance.
    pub fn new(inner: GenericBody) -> Self {
        Self(inner)
    }

    /// Access the inner generic instance.
    pub fn inner(&self) -> &GenericBody {
        &self.0
    }
}

impl ProtocolTrait for Body {
    fn protocol_kind(&self) -> &'static str {
        "webtransport_body"
    }
}

impl ResponseTrait for Body {
    fn response_kind(&self) -> &'static str {
        "body"
    }
}

impl GenericBodyTrait for Body {
    fn body_len(&self) -> usize {
        self.0.body_len()
    }
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
