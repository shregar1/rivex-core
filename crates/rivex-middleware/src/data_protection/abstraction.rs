//! Data protection trait interfaces and abstractions.

use crate::abstraction::MiddlewareTrait;

/// Trait for data protection components.
///
/// Each component implements its own operations as inherent methods
/// ([`KeyManager`] rotates keys, [`RawDataProtectorMiddleware`] protects
/// raw bytes, [`JSONDataProtectorMiddleware`] protects structured
/// payloads, the [`DataProtector`] facade implements all of them) and
/// implements this trait as a common identity marker.
///
/// [`KeyManager`]: super::key::KeyManager
/// [`RawDataProtectorMiddleware`]: super::raw::RawDataProtectorMiddleware
/// [`JSONDataProtectorMiddleware`]: super::json::JSONDataProtectorMiddleware
/// [`DataProtector`]: super::DataProtector
pub trait DataProtectionMiddlewareTrait: MiddlewareTrait {
    /// Identifies the role of the component (key, raw, json, facade).
    fn protection_kind(&self) -> &'static str;
}
