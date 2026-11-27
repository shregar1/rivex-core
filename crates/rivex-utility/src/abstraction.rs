//! Cross-cutting utility trait interfaces and abstractions.

/// Trait for cross-cutting utility components (CRC, hashing, id
/// minting, masking, signing, …).
///
/// Every utility implements its own operations as inherent methods
/// on a concrete type and implements this trait as a common
/// identity marker.
pub trait UtilityTrait: Send + Sync {
    /// Identifies the utility surface (`crc32`, `request_id`,
    /// `mask`, …).
    fn utility_kind(&self) -> &'static str;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compile-time check that a `dyn UtilityTrait` is
    /// object-safe (used to hold trait objects in collections).
    fn _is_object_safe(_: &dyn UtilityTrait) {}

    struct Marker(&'static str);

    impl UtilityTrait for Marker {
        fn utility_kind(&self) -> &'static str {
            self.0
        }
    }

    #[test]
    fn utility_kind_round_trips() {
        let m = Marker("test_kind");
        assert_eq!(m.utility_kind(), "test_kind");
        assert_eq!(
            std::mem::size_of::<&dyn UtilityTrait>(),
            std::mem::size_of::<usize>() * 2
        );
    }
}
