//! MQTT protocol abstraction.

use super::super::ProtocolTrait;

/// Trait for MQTT server / bridge / client components.
pub trait MQTTProtocolTrait: ProtocolTrait {
    /// Identifies the MQTT variant (`broker`, `bridge`, `client`,
    /// `ws_bridge`).
    fn mqtt_kind(&self) -> &'static str;
}
