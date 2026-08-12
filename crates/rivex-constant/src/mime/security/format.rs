use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct SecurityFormat;

impl SecurityFormat {
    pub const DER: &str = "der";
    pub const CER: &str = "cer";
    pub const CRT: &str = "crt";
    pub const PEM: &str = "pem";
    pub const KEY: &str = "key";
    pub const PUB: &str = "pub";
    pub const P7B: &str = "p7b";
    pub const P7C: &str = "p7c";
    pub const P7M: &str = "p7m";
    pub const P7S: &str = "p7s";
    pub const P12: &str = "p12";
    pub const PFX: &str = "pfx";
    pub const CSR: &str = "csr";
    pub const GPG: &str = "gpg";
    pub const PGP: &str = "pgp";
    pub const JWK: &str = "jwk";
    pub const JWS: &str = "jws";
    pub const JWE: &str = "jwe";
}

impl ConstantTrait for SecurityFormat {
    fn kind(&self) -> &'static str {
        "SecurityFormat"
    }
}


impl MimeConstantTrait for SecurityFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_security_formats() {
        assert_eq!(SecurityFormat::PEM, "pem");
        assert_eq!(SecurityFormat::P12, "p12");
    }
}
