use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct ModelContentType;

impl ModelContentType {
    pub const GLTF: &str = "model/gltf+json";
    pub const GLB: &str = "model/gltf-binary";
    pub const OBJ: &str = "model/obj";
    pub const STL: &str = "model/stl";
    pub const STEP: &str = "model/step";
    pub const IGES: &str = "model/iges";
}

impl ConstantTrait for ModelContentType {
    fn kind(&self) -> &'static str {
        "ModelContentType"
    }
}


impl MimeConstantTrait for ModelContentType {
    fn mime_kind(&self) -> &'static str {
        "content_type"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_content_types() {
        assert!(ModelContentType::GLTF.starts_with("model/"));
        assert!(ModelContentType::GLB.starts_with("model/"));
    }
}
