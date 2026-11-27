//! Real client-IP extraction utility.

use crate::abstraction::UtilityTrait;

/// Real client-IP extraction utility.
pub struct ClientIpExtractor;

impl ClientIpExtractor {
    /// Extract the real client IP from the standard `X-Forwarded-For`
    /// (first hop) or `X-Real-IP` header, falling back to
    /// `remote_addr`, and finally `127.0.0.1` when nothing is
    /// available.
    pub fn extract(headers: &[(String, String)], remote_addr: Option<&str>) -> String {
        for (k, v) in headers {
            if k.eq_ignore_ascii_case("x-forwarded-for") {
                let first = v.split(',').next().unwrap_or("").trim();
                if !first.is_empty() {
                    return first.to_string();
                }
            }
        }
        for (k, v) in headers {
            if k.eq_ignore_ascii_case("x-real-ip") && !v.is_empty() {
                return v.to_string();
            }
        }
        remote_addr.unwrap_or("127.0.0.1").to_string()
    }
}

impl UtilityTrait for ClientIpExtractor {
    fn utility_kind(&self) -> &'static str {
        "client_ip"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn forwarded() {
        let h = vec![("x-forwarded-for".into(), "1.2.3.4, 5.6.7.8".into())];
        assert_eq!(ClientIpExtractor::extract(&h, None), "1.2.3.4");
    }
    #[test]
    fn real_ip() {
        let h = vec![("x-real-ip".into(), "9.8.7.6".into())];
        assert_eq!(ClientIpExtractor::extract(&h, None), "9.8.7.6");
    }
    #[test]
    fn remote() {
        let h: Vec<(String, String)> = vec![];
        assert_eq!(ClientIpExtractor::extract(&h, Some("10.0.0.1")), "10.0.0.1");
    }
    #[test]
    fn default() {
        let h: Vec<(String, String)> = vec![];
        assert_eq!(ClientIpExtractor::extract(&h, None), "127.0.0.1");
    }
    #[test]
    fn utility_kind() {
        assert_eq!(ClientIpExtractor.utility_kind(), "client_ip");
    }
}
