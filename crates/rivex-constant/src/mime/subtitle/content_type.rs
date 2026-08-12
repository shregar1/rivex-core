use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct SubtitleContentType;

impl SubtitleContentType {
    pub const SRT: &str = "application/x-subrip";
    pub const VTT: &str = "text/vtt";
    pub const ASS: &str = "text/x-ssa";
    pub const SSA: &str = "text/x-ssa";
    pub const TTML: &str = "application/ttml+xml";
    pub const DFXP: &str = "application/ttml+xml";
    pub const SCC: &str = "application/x-scc";
    pub const SBV: &str = "text/x-sbv";
}

impl ConstantTrait for SubtitleContentType {
    fn kind(&self) -> &'static str {
        "SubtitleContentType"
    }
}


impl MimeConstantTrait for SubtitleContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_subtitle_content_types() {
        assert!(SubtitleContentType::VTT.starts_with("text/"));
    }
}
