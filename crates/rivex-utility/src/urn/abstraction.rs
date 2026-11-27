//! URN utility abstraction.

use crate::abstraction::UtilityTrait;

use super::UrnId;

/// Trait for URN id types (UUID, ULID, NanoID, …).
///
/// Combines the umbrella [`UtilityTrait`] (cross-cutting identity
/// marker) with the URN-specific [`UrnId`] (canonical string form
/// for URN composition) and adds a finer-grained [`urn_id_kind`](Self::urn_id_kind)
/// that distinguishes subvariants of the same id family
/// (`v4` vs `v7` UUID, `21` chars vs `10` chars NanoID, …).
pub trait URNUtilityTrait: UtilityTrait + UrnId {
    /// Finer-grained kind for this specific id (e.g. `v4` /
    /// `v7` / `nil` for UUIDs, length for NanoIDs).
    fn urn_id_kind(&self) -> &'static str;
}
