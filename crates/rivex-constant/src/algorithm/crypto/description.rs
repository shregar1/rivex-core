use crate::abstraction::ConstantTrait;

use super::super::abstraction::AlgorithmConstantTrait;
use super::abstraction::CryptoConstantTrait;

pub struct CryptoDescription;

impl CryptoDescription {
    pub const AES_128_CBC: &str =
        "AES-128 in CBC mode — 128-bit key, block cipher with cipher-block-chaining. Requires random IVs.";
    pub const AES_128_GCM: &str =
        "AES-128 in GCM mode — authenticated encryption with associated data (AEAD). Recommended for new code.";
    pub const AES_256_CBC: &str =
        "AES-256 in CBC mode — 256-bit key, CBC mode. Stronger key but same mode caveats as 128-bit variant.";
    pub const AES_256_GCM: &str =
        "AES-256 in GCM mode — 256-bit key AEAD. Highest security level commonly used with TLS 1.3.";
    pub const CHACHA20_POLY1305: &str =
        "ChaCha20-Poly1305 — modern AEAD cipher that does not rely on hardware AES-NI instructions.";
    pub const RSA_2048: &str =
        "RSA with 2048-bit modulus — minimum key size considered acceptable for new deployments.";
    pub const RSA_3072: &str =
        "RSA with 3072-bit modulus — recommended for data protected beyond 2030.";
    pub const RSA_4096: &str =
        "RSA with 4096-bit modulus — highest commonly used RSA key size.";
    pub const ECDSA_P256: &str =
        "ECDSA on the NIST P-256 curve — widely supported elliptic-curve signature scheme.";
    pub const ECDSA_P384: &str =
        "ECDSA on the NIST P-384 curve — higher-security variant for long-lived signatures.";
    pub const ED25519: &str =
        "Ed25519 — modern Edwards-curve signature scheme offering high speed and small signatures.";
    pub const X25519: &str =
        "X25519 — modern elliptic-curve Diffie–Hellman key-agreement primitive.";
    pub const RSA_OAEP: &str =
        "RSA-OAEP — RSA Optimal Asymmetric Encryption Padding, used for RSA-based encryption.";
    pub const RSA_PSS: &str =
        "RSA-PSS — Probabilistic Signature Scheme, recommended padding for RSA signatures.";
}

impl ConstantTrait for CryptoDescription {
    fn kind(&self) -> &'static str {
        "CryptoDescription"
    }
}

impl AlgorithmConstantTrait for CryptoDescription {
    fn algo_kind(&self) -> &'static str {
        "crypto"
    }
}

impl CryptoConstantTrait for CryptoDescription {
    fn crypto_kind(&self) -> &'static str {
        "description"
    }
}
