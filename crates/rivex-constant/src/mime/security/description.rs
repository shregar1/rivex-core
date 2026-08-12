use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct SecurityDescription;

impl SecurityDescription {
    pub const DER: &str = "DER — Distinguished Encoding Rules binary X.509 certificate.";
    pub const CER: &str = "CER — alternate file extension for DER-encoded certificates.";
    pub const CRT: &str = "CRT — alternate file extension for X.509 certificates (often PEM-encoded).";
    pub const PEM: &str = "PEM — Privacy-Enhanced Mail ASCII-armored encoding of cryptographic material.";
    pub const KEY: &str = "KEY — generic file extension for private key material.";
    pub const PUB: &str = "PUB — file extension for public key material.";
    pub const P12: &str = "PKCS#12 — binary format bundling a private key with its X.509 certificate.";
    pub const PFX: &str = "PFX — predecessor to PKCS#12 with the same role.";
    pub const P7M: &str = "PKCS#7 MIME — cryptographically signed or encrypted message.";
    pub const P7S: &str = "PKCS#7 Signature — detached cryptographic signature.";
    pub const JWK: &str = "JSON Web Key — JSON representation of a cryptographic key.";
    pub const JWS: &str = "JSON Web Signature — JSON representation of a signed payload.";
    pub const JWE: &str = "JSON Web Encryption — JSON representation of an encrypted payload.";
    pub const CSR: &str = "Certificate Signing Request — PKCS#10 request for a new certificate.";
}

impl ConstantTrait for SecurityDescription {
    fn kind(&self) -> &'static str {
        "SecurityDescription"
    }
}


impl MimeConstantTrait for SecurityDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!SecurityDescription::PEM.is_empty());
        assert!(!SecurityDescription::JWK.is_empty());
    }
}
