
use super::super::abstraction::CryptoConstantTrait;

/// Trait for key-exchange (key agreement and key transport) algorithm constants.
pub trait KeyExchangeConstantTrait: CryptoConstantTrait {
    fn key_exchange_kind(&self) -> &'static str;
}
