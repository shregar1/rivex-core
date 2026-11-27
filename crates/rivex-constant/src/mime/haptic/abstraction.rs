use super::super::abstraction::MimeConstantTrait;

pub trait HapticConstantTrait: MimeConstantTrait {
    fn haptic_kind(&self) -> &'static str;
}

