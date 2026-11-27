//! webtransport response version.


use super::abstraction::ResponseTrait;
use crate::protocol::ProtocolTrait;
use crate::protocol::response::{
    Version as GenericVersion, ResponseVersionTrait as GenericVersionTrait,
};

/// webtransport-specific version component.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Version(pub GenericVersion);

impl Version {
    /// Wrap a generic instance.
    pub fn new(inner: GenericVersion) -> Self {
        Self(inner)
    }

    /// Access the inner generic instance.
    pub fn inner(&self) -> &GenericVersion {
        &self.0
    }
}

impl ProtocolTrait for Version {
    fn protocol_kind(&self) -> &'static str {
        "webtransport_version"
    }
}

impl ResponseTrait for Version {
    fn response_kind(&self) -> &'static str {
        "version"
    }
}

impl GenericVersionTrait for Version {
    fn version_name(&self) -> &'static str {
        self.0.version_name()
    }
}
