use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct SubtitleDescription;

impl SubtitleDescription {
    pub const SRT: &str = "SubRip — popular plaintext subtitle format with timecodes.";
    pub const VTT: &str = "WebVTT — Web Video Text Tracks format for HTML5 video captions and subtitles.";
    pub const ASS: &str = "Advanced SubStation Alpha — styled subtitle format with positioning and effects.";
    pub const SSA: &str = "SubStation Alpha — predecessor to ASS, widely supported by media players.";
    pub const TTML: &str = "Timed Text Markup Language — XML-based captioning format from W3C.";
    pub const DFXP: &str = "Distribution Format Exchange Profile — captioning profile of TTML.";
    pub const SCC: &str = "Scenarist Closed Caption — broadcast closed caption file format.";
    pub const SBV: &str = "SubViewer — subtitle format originally created for YouTube.";
    pub const STL: &str = "Spruce Subtitle File — European Broadcasting Union subtitle format.";
    pub const SAMI: &str = "Synchronized Accessible Media Interchange — Microsoft accessibility captions.";
}

impl ConstantTrait for SubtitleDescription {
    fn kind(&self) -> &'static str {
        "SubtitleDescription"
    }
}


impl MimeConstantTrait for SubtitleDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!SubtitleDescription::SRT.is_empty());
        assert!(!SubtitleDescription::VTT.is_empty());
    }
}
