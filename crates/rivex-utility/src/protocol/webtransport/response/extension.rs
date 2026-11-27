//! webtransport response extension.


use super::abstraction::ResponseTrait;
use crate::protocol::ProtocolTrait;
use crate::protocol::response::{
    Extension as GenericExtension, ResponseExtensionTrait as GenericExtensionTrait,
};

/// webtransport-specific extension component.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Extension(pub GenericExtension);

impl Extension {
    /// Wrap a generic instance.
    pub fn new(inner: GenericExtension) -> Self {
        Self(inner)
    }

    /// Access the inner generic instance.
    pub fn inner(&self) -> &GenericExtension {
        &self.0
    }
}

impl ProtocolTrait for Extension {
    fn protocol_kind(&self) -> &'static str {
        "webtransport_extension"
    }
}

impl ResponseTrait for Extension {
    fn response_kind(&self) -> &'static str {
        "extension"
    }
}

impl GenericExtensionTrait for Extension {
    fn extension_key(&self) -> &str {
        self.0.extension_key()
    }
}
