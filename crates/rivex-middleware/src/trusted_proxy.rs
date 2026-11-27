//! Trusted-proxy CIDR matcher.

use std::net::SocketAddr;

use ipnet::IpNet;

/// Helper for matching a `SocketAddr` against a list of trusted
/// proxy CIDRs.
pub struct TrustedProxyMatcher;

impl TrustedProxyMatcher {
    /// Return `true` if `addr` falls within any of the given
    /// `nets` (IPv4 or IPv6 CIDRs).
    pub fn is_trusted(addr: SocketAddr, nets: &[IpNet]) -> bool {
        nets.iter().any(|net| net.contains(&addr.ip()))
    }
}
