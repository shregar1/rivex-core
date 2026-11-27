//! webtransport request method.


use super::abstraction::RequestTrait;
use crate::protocol::ProtocolTrait;
use crate::protocol::request::{
    Method as GenericMethod, MethodTrait as GenericMethodTrait,
};

/// webtransport-specific method component.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Method(pub GenericMethod);

impl Method {
    /// Wrap a generic instance.
    pub fn new(inner: GenericMethod) -> Self {
        Self(inner)
    }

    /// Access the inner generic instance.
    pub fn inner(&self) -> &GenericMethod {
        &self.0
    }
}

impl ProtocolTrait for Method {
    fn protocol_kind(&self) -> &'static str {
        "webtransport_method"
    }
}

impl RequestTrait for Method {
    fn request_kind(&self) -> &'static str {
        "method"
    }
}

impl GenericMethodTrait for Method {
    fn method_name(&self) -> &'static str {
        self.0.method_name()
    }
}
