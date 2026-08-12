use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct HapticFormat;

impl HapticFormat {
    pub const HAPTIC_XML: &str = "haptic-xml";
    pub const HAPTIC_BINARY: &str = "haptic-binary";
    pub const IVT: &str = "ivt";
}

impl ConstantTrait for HapticFormat {
    fn kind(&self) -> &'static str {
        "HapticFormat"
    }
}


impl MimeConstantTrait for HapticFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_haptic_formats() {
        assert_eq!(HapticFormat::IVT, "ivt");
    }
}
