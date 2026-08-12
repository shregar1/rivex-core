use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct HapticContentType;

impl HapticContentType {
    pub const HAPTIC_XML: &str = "application/haptic+xml";
    pub const HAPTIC_BINARY: &str = "application/haptic";
    pub const IVT: &str = "application/haptic+ivt";
}

impl ConstantTrait for HapticContentType {
    fn kind(&self) -> &'static str {
        "HapticContentType"
    }
}


impl MimeConstantTrait for HapticContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_haptic_content_types() {
        assert!(HapticContentType::HAPTIC_XML.starts_with("application/"));
    }
}
