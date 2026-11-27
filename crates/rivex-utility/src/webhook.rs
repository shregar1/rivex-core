//! Webhook signature verification.

use crate::abstraction::UtilityTrait;
use crate::base64::Base64Util;
use crate::crypto::CryptoUtil;

/// Webhook signature verification.
pub struct WebhookVerifier;

impl WebhookVerifier {
    /// Verify a generic HMAC-SHA-256 webhook signature.
    pub fn verify_generic(payload: &[u8], signature: &str, secret: &[u8]) -> bool {
        let expected = hex_encode(&CryptoUtil::hmac_sha256(secret, payload));
        CryptoUtil::constant_time_str_eq(&expected, signature)
    }

    /// Verify a GitHub webhook signature
    /// (`X-Hub-Signature-256: sha256=<hex>`).
    pub fn verify_github(payload: &[u8], signature: &str, secret: &[u8]) -> bool {
        let sig_hex = signature.strip_prefix("sha256=").unwrap_or(signature);
        let expected = hex_encode(&CryptoUtil::hmac_sha256(secret, payload));
        CryptoUtil::constant_time_str_eq(&expected, sig_hex)
    }

    /// Verify a Stripe webhook signature
    /// (`Stripe-Signature: t=<ts>,v1=<hex>,...`).
    /// `tolerance` is the maximum allowed age in seconds; pass 0
    /// to disable the timestamp check.
    pub fn verify_stripe(
        payload: &[u8],
        signature: &str,
        secret: &[u8],
        tolerance: u64,
    ) -> Result<bool, String> {
        let mut parts: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
        for item in signature.split(',') {
            let item = item.trim();
            if let Some(pos) = item.find('=') {
                parts.insert(&item[..pos], &item[pos + 1..]);
            }
        }
        let timestamp_str = parts.get("t").ok_or("missing t component")?;
        let sig_hex = parts.get("v1").ok_or("missing v1 component")?;
        let timestamp: u64 = timestamp_str.parse().map_err(|_| "invalid timestamp")?;

        if tolerance > 0 {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let diff = if now > timestamp { now - timestamp } else { timestamp - now };
            if diff > tolerance {
                return Err("timestamp outside tolerance window".into());
            }
        }

        let signed_payload = format!("{}.", timestamp);
        let mut signed = signed_payload.into_bytes();
        signed.extend_from_slice(payload);
        let expected = hex_encode(&CryptoUtil::hmac_sha256(secret, &signed));
        if CryptoUtil::constant_time_str_eq(&expected, sig_hex) {
            Ok(true)
        } else {
            Err("signature mismatch".into())
        }
    }

    /// Dispatch to the right verifier based on provider name.
    pub fn verify(
        payload: &[u8],
        signature: &str,
        secret: &[u8],
        provider: &str,
        tolerance: u64,
    ) -> Result<bool, String> {
        match provider {
            "stripe" => Self::verify_stripe(payload, signature, secret, tolerance),
            "github" => Ok(Self::verify_github(payload, signature, secret)),
            _ => Ok(Self::verify_generic(payload, signature, secret)),
        }
    }
}

impl UtilityTrait for WebhookVerifier {
    fn utility_kind(&self) -> &'static str {
        "webhook"
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generic() {
        let p = b"test body";
        let s = b"whsec";
        let sig = hex_encode(&CryptoUtil::hmac_sha256(s, p));
        assert!(WebhookVerifier::verify_generic(p, &sig, s));
        assert!(!WebhookVerifier::verify_generic(p, "deadbeef", s));
    }
    #[test]
    fn github() {
        let p = b"payload";
        let s = b"secret";
        let raw = hex_encode(&CryptoUtil::hmac_sha256(s, p));
        let header = format!("sha256={raw}");
        assert!(WebhookVerifier::verify_github(p, &header, s));
        assert!(!WebhookVerifier::verify_github(p, "sha256=bad", s));
    }
    #[test]
    fn stripe_valid() {
        let p = br#"{"id":"evt_123"}"#;
        let s = b"whsec_stripe";
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let mut signed = format!("{}.", ts).into_bytes();
        signed.extend_from_slice(p);
        let sig = hex_encode(&CryptoUtil::hmac_sha256(s, &signed));
        let header = format!("t={ts},v1={sig},v0=deadbeef");
        assert_eq!(WebhookVerifier::verify_stripe(p, &header, s, 300).unwrap(), true);
    }
    #[test]
    fn stripe_tolerance() {
        let p = b"body";
        let s = b"secret";
        let old = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0) - 1000;
        let mut signed = format!("{}.", old).into_bytes();
        signed.extend_from_slice(p);
        let sig = hex_encode(&CryptoUtil::hmac_sha256(s, &signed));
        let header = format!("t={old},v1={sig}");
        assert!(WebhookVerifier::verify_stripe(p, &header, s, 300).is_err());
    }
    #[test]
    fn dispatch() {
        let p = b"data";
        let s = b"key";
        let sig = hex_encode(&CryptoUtil::hmac_sha256(s, p));
        assert!(WebhookVerifier::verify(p, &sig, s, "generic", 0).unwrap());
        assert!(WebhookVerifier::verify(p, &format!("sha256={sig}"), s, "github", 0).unwrap());
    }
    #[test]
    fn utility_kind() {
        assert_eq!(WebhookVerifier.utility_kind(), "webhook");
    }
}
