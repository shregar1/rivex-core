use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct HapticDescription;

impl HapticDescription {
    pub const HAPTIC_XML: &str = "Haptic XML — XML-based format for describing tactile effects.";
    pub const HAPTIC_BINARY: &str = "Haptic Binary — compact binary encoding of haptic effect data.";
    pub const IVT: &str = "Immersion Vibration Triggers — compact format for tactile vibration patterns.";
}

impl ConstantTrait for HapticDescription {
    fn kind(&self) -> &'static str {
        "HapticDescription"
    }
}


impl MimeConstantTrait for HapticDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!HapticDescription::HAPTIC_XML.is_empty());
    }
}
