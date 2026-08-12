use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct SecurityContentType;

impl SecurityContentType {
    pub const PEM: &str = "application/x-pem-file";
    pub const DER: &str = "application/x-x509-ca-cert";
    pub const CERT: &str = "application/x-x509-ca-cert";
    pub const P12: &str = "application/x-pkcs12";
    pub const PFX: &str = "application/x-pkcs12";
    pub const P7M: &str = "application/pkcs7-mime";
    pub const P7S: &str = "application/pkcs7-signature";
    pub const JWK: &str = "application/jwk+json";
    pub const JWS: &str = "application/jose";
    pub const JWE: &str = "application/jose";
    pub const CSR: &str = "application/pkcs10";
    pub const PGP: &str = "application/pgp-encrypted";
}

impl ConstantTrait for SecurityContentType {
    fn kind(&self) -> &'static str {
        "SecurityContentType"
    }
}


impl MimeConstantTrait for SecurityContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_security_content_types() {
        assert!(SecurityContentType::P12.starts_with("application/"));
    }
}
