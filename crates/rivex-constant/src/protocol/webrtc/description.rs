use crate::abstraction::ConstantTrait;

use super::abstraction::WebRTCConstantTrait;

pub struct WebRTCDescription;

impl WebRTCDescription {
    pub const ICE: &str = "Interactive Connectivity Establishment — discovers the network paths between peers.";
    pub const SDP: &str = "Session Description Protocol — describes multimedia sessions for offer/answer negotiation.";
    pub const DTLS: &str = "Datagram Transport Layer Security — encrypts the SRTP media and key exchange.";
    pub const SRTP: &str = "Secure Real-time Transport Protocol — encrypted media transport.";
    pub const STUN: &str = "Session Traversal Utilities for NAT — assists in NAT traversal by discovering public addresses.";
    pub const TURN: &str = "Traversal Using Relays around NAT — relays media when direct peer-to-peer fails.";
    pub const OFFER: &str = "An SDP offer describing the session a caller wishes to establish.";
    pub const ANSWER: &str = "An SDP answer accepting (or rejecting) the terms of an offer.";
}

impl ConstantTrait for WebRTCDescription {
    fn kind(&self) -> &'static str {
        "WebRTCDescription"
    }
}

impl WebRTCConstantTrait for WebRTCDescription {
    fn rtc_kind(&self) -> &'static str {
        "description"
    }
}
