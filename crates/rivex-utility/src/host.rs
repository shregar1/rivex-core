//! Trusted-host check utility.

use crate::abstraction::UtilityTrait;

/// Trusted-host check utility.
pub struct TrustedHost;

impl TrustedHost {
    /// Is `host_header` allowed by `allowed_hosts`? The
    /// `host_header` is stripped of an optional `:port` before
    /// comparison; an entry of `"*"` in `allowed_hosts` matches
    /// anything.
    pub fn check(host_header: &str, allowed_hosts: &[&str]) -> bool {
        if allowed_hosts.contains(&"*") {
            return true;
        }
        let host = match host_header.rfind(':') {
            Some(pos) => &host_header[..pos],
            None => host_header,
        };
        allowed_hosts
            .iter()
            .any(|allowed| host.eq_ignore_ascii_case(allowed))
    }
}

impl UtilityTrait for TrustedHost {
    fn utility_kind(&self) -> &'static str {
        "trusted_host"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact() {
        assert!(TrustedHost::check("example.com", &["example.com"]));
    }
    #[test]
    fn with_port() {
        assert!(TrustedHost::check("example.com:8080", &["example.com"]));
    }
    #[test]
    fn wildcard() {
        assert!(TrustedHost::check("anything.test", &["*"]));
    }
    #[test]
    fn not_allowed() {
        assert!(!TrustedHost::check("evil.com", &["example.com"]));
    }
    #[test]
    fn case_insensitive() {
        assert!(TrustedHost::check("Example.COM", &["example.com"]));
    }
    #[test]
    fn utility_kind() {
        assert_eq!(TrustedHost.utility_kind(), "trusted_host");
    }
}
