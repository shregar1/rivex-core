//! webtransport request uri.


use super::abstraction::RequestTrait;
use crate::protocol::ProtocolTrait;
use crate::protocol::request::{
    Uri as GenericUri, UriTrait as GenericUriTrait,
};

/// webtransport-specific uri component.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Uri(pub GenericUri);

impl Uri {
    /// Wrap a generic instance.
    pub fn new(inner: GenericUri) -> Self {
        Self(inner)
    }

    /// Access the inner generic instance.
    pub fn inner(&self) -> &GenericUri {
        &self.0
    }
}

impl ProtocolTrait for Uri {
    fn protocol_kind(&self) -> &'static str {
        "webtransport_uri"
    }
}

impl RequestTrait for Uri {
    fn request_kind(&self) -> &'static str {
        "uri"
    }
}

impl GenericUriTrait for Uri {
    fn path(&self) -> &str {
        self.0.path()
    }
    fn query(&self) -> &str {
        self.0.query()
    }
    fn scheme(&self) -> &str {
        self.0.scheme()
    }
}
