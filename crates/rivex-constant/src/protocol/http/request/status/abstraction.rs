use super::super::abstraction::RequestConstantTrait;

/// Trait for HTTP request-side status constants.
///
/// Extends [`RequestConstantTrait`] and exposes a `status_kind`
/// identifying whether the type holds numeric codes or string labels.
pub trait RequestStatusConstantTrait: RequestConstantTrait {
    fn status_kind(&self) -> &'static str;
}
