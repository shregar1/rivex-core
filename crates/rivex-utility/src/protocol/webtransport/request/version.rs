//! webtransport request version.


use super::abstraction::RequestTrait;
use crate::protocol::ProtocolTrait;
use crate::protocol::request::{
    Version as GenericVersion, VersionTrait as GenericVersionTrait,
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

impl RequestTrait for Version {
    fn request_kind(&self) -> &'static str {
        "version"
    }
}

impl GenericVersionTrait for Version {
    fn version_name(&self) -> &'static str {
        self.0.version_name()
    }
}
