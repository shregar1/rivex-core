use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct SubtitleFormat;

impl SubtitleFormat {
    pub const SRT: &str = "srt";
    pub const VTT: &str = "vtt";
    pub const ASS: &str = "ass";
    pub const SSA: &str = "ssa";
    pub const TTML: &str = "ttml";
    pub const DFXP: &str = "dfxp";
    pub const SCC: &str = "scc";
    pub const SBV: &str = "sbv";
    pub const STL: &str = "stl";
    pub const SAMI: &str = "smi";
}

impl ConstantTrait for SubtitleFormat {
    fn kind(&self) -> &'static str {
        "SubtitleFormat"
    }
}


impl MimeConstantTrait for SubtitleFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_subtitle_formats() {
        assert_eq!(SubtitleFormat::SRT, "srt");
        assert_eq!(SubtitleFormat::VTT, "vtt");
    }
}
