use crate::abstraction::ConstantTrait;

use super::super::abstraction::AlgorithmConstantTrait;
use super::abstraction::EncodingConstantTrait;

pub struct EncodingDescription;

impl EncodingDescription {
    pub const BASE64: &str =
        "Base64 — encodes arbitrary bytes into a 64-character ASCII alphabet; common in HTTP, JWT, and PEM files.";
    pub const BASE64_URL: &str =
        "Base64-URL — Base64 variant that replaces + and / with URL-safe characters; used in JWT and URL tokens.";
    pub const BASE32: &str =
        "Base32 — encodes bytes using a 32-character alphabet; case-insensitive and human-typable.";
    pub const BASE16_HEX: &str =
        "Base16 (Hex) — encodes each byte as two hexadecimal digits; common for hashes and binary IDs.";
    pub const URL_PERCENT: &str =
        "URL Percent-encoding — escapes reserved characters in URIs as %XX sequences.";
    pub const HTML_ENTITY: &str =
        "HTML Entity — encodes special characters as named or numeric entities (e.g. &amp;, &#38;).";
    pub const JSON_ESCAPE: &str =
        "JSON Escape — encodes control characters and quotes as \\uXXXX or \\X sequences inside JSON strings.";
    pub const UTF8: &str =
        "UTF-8 — variable-width Unicode encoding that is the dominant encoding on the web.";
    pub const UTF16: &str =
        "UTF-16 — variable-width Unicode encoding used by Windows and Java internals.";
    pub const ASCII: &str =
        "ASCII — 7-bit encoding covering the basic Latin alphabet, digits, and punctuation.";
    pub const QUOTED_PRINTABLE: &str =
        "Quoted-Printable — encodes bytes outside the ASCII printable range as =XX sequences; used in email.";
}

impl ConstantTrait for EncodingDescription {
    fn kind(&self) -> &'static str {
        "EncodingDescription"
    }
}

impl AlgorithmConstantTrait for EncodingDescription {
    fn algo_kind(&self) -> &'static str {
        "encoding"
    }
}

impl EncodingConstantTrait for EncodingDescription {
    fn encoding_kind(&self) -> &'static str {
        "description"
    }
}
