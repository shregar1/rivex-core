use crate::abstraction::ConstantTrait;

use super::abstraction::HTTPConstantTrait;

pub struct Chunk;

impl Chunk {
    pub const DEFAULT: usize = 8192;
    pub const LARGE: usize = 65536;
}

impl ConstantTrait for Chunk {
    fn kind(&self) -> &'static str {
        "Chunk"
    }
}

impl HTTPConstantTrait for Chunk {
    fn http_kind(&self) -> &'static str {
        "chunk"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chunk_sizes() {
        assert!(Chunk::DEFAULT > 0);
        assert!(Chunk::LARGE >= Chunk::DEFAULT);
    }
}
