use super::abstraction::ConstantTrait;

pub struct Processing;

impl Processing {
    pub const MIN_RECURSION_DEPTH: u32 = 1;
    pub const DEFAULT_RECURSION_DEPTH: u32 = 128;
    pub const MAX_RECURSION_DEPTH: u32 = 1024;

    pub const MIN_JSON_DEPTH: u32 = 1;
    pub const DEFAULT_JSON_DEPTH: u32 = 64;
    pub const MAX_JSON_DEPTH: u32 = 512;

    pub const MIN_REGEX_CACHE_SIZE: usize = 0;
    pub const DEFAULT_REGEX_CACHE_SIZE: usize = 256;
    pub const MAX_REGEX_CACHE_SIZE: usize = 65_536;
}

impl ConstantTrait for Processing {
    fn kind(&self) -> &'static str {
        "Processing"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_processing_bounds_ordered() {
        assert!(Processing::MIN_RECURSION_DEPTH <= Processing::DEFAULT_RECURSION_DEPTH);
        assert!(Processing::DEFAULT_RECURSION_DEPTH <= Processing::MAX_RECURSION_DEPTH);
        assert!(Processing::MIN_JSON_DEPTH <= Processing::DEFAULT_JSON_DEPTH);
        assert!(Processing::DEFAULT_JSON_DEPTH <= Processing::MAX_JSON_DEPTH);
        assert!(Processing::MIN_REGEX_CACHE_SIZE <= Processing::DEFAULT_REGEX_CACHE_SIZE);
        assert!(Processing::DEFAULT_REGEX_CACHE_SIZE <= Processing::MAX_REGEX_CACHE_SIZE);
    }
}
