//! Utility trait interfaces for the observability domain.

/// Trait for observability utility components (request-id minting,
/// metrics state plumbing, tracing setup, ...). The utilities live
/// in their own modules and implement this trait as a common
/// identity marker.
pub trait UtilityTrait: Send + Sync {
    /// Identifies the utility kind (`request_id`, `metrics`,
    /// `tracing`).
    fn utility_kind(&self) -> &'static str;
}
