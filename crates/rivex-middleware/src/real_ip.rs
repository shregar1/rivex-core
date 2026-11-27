//! Real client IP extraction middleware.
//!
//! Reads `X-Forwarded-For` / `X-Real-IP` from the request and
//! installs the result as a [`ClientIp`] request extension — but
//! **only** when the immediate peer is in the configured
//! `trusted_proxies` list. Without that check, any client could
//! spoof its IP by setting the header themselves.

use std::net::{IpAddr, SocketAddr};

use crate::abstraction::MiddlewareTrait;
use crate::pipeline::{Middleware, Next};
use crate::trusted_proxy::TrustedProxyMatcher;
use ipnet::IpNet;
use rivex_http::{BoxFuture, Request, Response};

/// Real client IP, extracted from a trusted reverse proxy's
/// `X-Forwarded-For` / `X-Real-IP` header and stored as a
/// request extension.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClientIp(pub IpAddr);

/// Trait for real-IP middleware components.
pub trait RealIpMiddlewareTrait: MiddlewareTrait {
    /// Identifies the real-IP strategy (`xff`, `x_real_ip`).
    fn real_ip_kind(&self) -> &'static str;
}

/// Middleware that extracts the real client IP from
/// `X-Forwarded-For` (default) or `X-Real-IP` when the request
/// came from a trusted proxy. The result is installed as a
/// [`ClientIp`] request extension; the original
/// `request.remote_addr` stays untouched so handlers that need
/// the socket peer can still read it.
pub struct RealIpMiddleware {
    /// CIDRs of trusted reverse proxies. Empty = no header is
    /// trusted (extension is never set).
    trusted_proxies: Vec<IpNet>,
    /// Header carrying the `X-Forwarded-For` chain.
    xff_header: String,
    /// Header carrying the single-hop real IP fallback.
    x_real_ip_header: String,
}

impl RealIpMiddleware {
    /// Build a middleware that trusts `trusted_proxies`. With an
    /// empty list the extension is never installed (safe default
    /// for direct-connect deployments).
    pub fn new(trusted_proxies: Vec<IpNet>) -> Self {
        Self {
            trusted_proxies,
            xff_header: "x-forwarded-for".to_string(),
            x_real_ip_header: "x-real-ip".to_string(),
        }
    }

    /// Override the header names (case-insensitive).
    pub fn with_headers(mut self, xff: &str, x_real_ip: &str) -> Self {
        self.xff_header = xff.to_string();
        self.x_real_ip_header = x_real_ip.to_string();
        self
    }
}

impl MiddlewareTrait for RealIpMiddleware {
    fn middleware_kind(&self) -> &'static str {
        "real_ip"
    }
}

impl RealIpMiddlewareTrait for RealIpMiddleware {
    fn real_ip_kind(&self) -> &'static str {
        "xff"
    }
}

impl Middleware for RealIpMiddleware {
    fn process<'a>(
        &'a self,
        mut request: Request,
        next: Next<'a>,
    ) -> BoxFuture<'a, Response> {
        if let Some(ip) = extract_real_ip(
            &request,
            &self.trusted_proxies,
            &self.xff_header,
            &self.x_real_ip_header,
        ) {
            request.set_extension(ClientIp(ip));
        }
        Box::pin(async move { next.run(request).await })
    }
}

fn extract_real_ip(
    request: &Request,
    trusted: &[IpNet],
    xff_header: &str,
    x_real_ip_header: &str,
) -> Option<IpAddr> {
    let remote = request.remote_addr?;
    if !TrustedProxyMatcher::is_trusted(remote, trusted) {
        return None;
    }

    if let Some(v) = request.header(xff_header) {
        let entries: Vec<&str> = v
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        // Walk from the rightmost (closest to us) until we find
        // an untrusted IP — that is the original client. If every
        // entry is trusted, the leftmost is the client.
        for entry in entries.iter().rev() {
            if let Some(ip) = parse_ip_or_addr(entry) {
                if !TrustedProxyMatcher::is_trusted(SocketAddr::new(ip, 0), trusted) {
                    return Some(ip);
                }
            }
        }
        if let Some(first) = entries.first() {
            if let Some(ip) = parse_ip_or_addr(first) {
                return Some(ip);
            }
        }
    }

    if let Some(v) = request.header(x_real_ip_header) {
        if let Some(ip) = parse_ip_or_addr(v.trim()) {
            return Some(ip);
        }
    }

    None
}

fn parse_ip_or_addr(s: &str) -> Option<IpAddr> {
    if let Ok(addr) = s.parse::<SocketAddr>() {
        return Some(addr.ip());
    }
    if let Ok(ip) = s.parse::<IpAddr>() {
        return Some(ip);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::Next;
    use rivex_http::{Bytes, Method, Request, Response, StatusCode, URI};
    use std::net::Ipv4Addr;
    use std::sync::{Arc, Mutex};

    fn make_request(remote: Option<&str>, xff: Option<&str>) -> Request {
        let mut req = Request::new(
            Method::GET,
            URI::from_static("/test"),
            Default::default(),
            Bytes::new(),
        );
        if let Some(addr) = remote {
            req = req.with_remote_addr(addr.parse().unwrap());
        }
        if let Some(v) = xff {
            req.headers.insert("x-forwarded-for", v.parse().unwrap());
        }
        req
    }

    fn endpoint_with_capture(
        captured: Arc<Mutex<Option<IpAddr>>>,
    ) -> impl Fn(Request) -> BoxFuture<'static, Response> + Send + Sync {
        move |r: Request| {
            let cap = captured.clone();
            Box::pin(async move {
                *cap.lock().unwrap() = r.extension::<ClientIp>().map(|c| c.0);
                Response::new(StatusCode::OK)
            })
        }
    }

    fn trusted() -> Vec<IpNet> {
        vec!["10.0.0.0/8".parse().unwrap()]
    }

    #[test]
    fn matcher_trusts_cidr() {
        let nets = trusted();
        let in_range: SocketAddr = "10.1.2.3:80".parse().unwrap();
        let out_of_range: SocketAddr = "192.168.0.1:80".parse().unwrap();
        assert!(TrustedProxyMatcher::is_trusted(in_range, &nets));
        assert!(!TrustedProxyMatcher::is_trusted(out_of_range, &nets));
    }

    #[tokio::test]
    async fn ignores_xff_from_untrusted_peer() {
        let mw = RealIpMiddleware::new(trusted());
        let cap = Arc::new(Mutex::new(None));
        let ep = endpoint_with_capture(cap.clone());
        let next = Next::new(&[], &ep);
        let _ = mw
            .process(make_request(Some("192.168.0.1:443"), Some("1.2.3.4")), next)
            .await;
        assert!(cap.lock().unwrap().is_none());
    }

    #[tokio::test]
    async fn extracts_leftmost_xff_when_all_proxies_trusted() {
        let mw = RealIpMiddleware::new(trusted());
        let cap = Arc::new(Mutex::new(None));
        let ep = endpoint_with_capture(cap.clone());
        let next = Next::new(&[], &ep);
        let _ = mw
            .process(
                make_request(Some("10.0.0.1:443"), Some("1.2.3.4, 10.0.0.2")),
                next,
            )
            .await;
        assert_eq!(cap.lock().unwrap().unwrap(), Ipv4Addr::new(1, 2, 3, 4));
    }

    #[tokio::test]
    async fn walks_xff_right_to_left_until_untrusted() {
        let mw = RealIpMiddleware::new(trusted());
        let cap = Arc::new(Mutex::new(None));
        let ep = endpoint_with_capture(cap.clone());
        let next = Next::new(&[], &ep);
        let _ = mw
            .process(
                make_request(Some("10.0.0.1:443"), Some("1.2.3.4, 10.0.0.5")),
                next,
            )
            .await;
        assert_eq!(cap.lock().unwrap().unwrap(), Ipv4Addr::new(1, 2, 3, 4));
    }

    #[tokio::test]
    async fn falls_back_to_x_real_ip() {
        let mw = RealIpMiddleware::new(trusted());
        let cap = Arc::new(Mutex::new(None));
        let mut req = Request::new(
            Method::GET,
            URI::from_static("/test"),
            Default::default(),
            Bytes::new(),
        )
        .with_remote_addr("10.0.0.1:443".parse().unwrap());
        req.headers.insert("x-real-ip", "5.6.7.8".parse().unwrap());
        let ep = endpoint_with_capture(cap.clone());
        let next = Next::new(&[], &ep);
        let _ = mw.process(req, next).await;
        assert_eq!(cap.lock().unwrap().unwrap(), Ipv4Addr::new(5, 6, 7, 8));
    }
}
