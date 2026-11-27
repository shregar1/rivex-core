//! DTO trait interfaces for the observability domain.

/// Marker trait for observability DTOs (metric snapshots,
/// configuration records, ...). Lets generic code enumerate the
/// DTO surface without committing to a concrete type.
pub trait DtoTrait: Send + Sync {
    /// Identifies the DTO kind (`metrics`, `config`, ...).
    fn dto_kind(&self) -> &'static str;
}
