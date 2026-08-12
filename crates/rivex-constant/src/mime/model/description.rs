use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct ModelDescription;

impl ModelDescription {
    pub const GLTF: &str = "glTF JSON — runtime 3D asset transmission format using JSON for the structure.";
    pub const GLB: &str = "glTF Binary — binary container for 3D scenes bundling geometry, textures, and shaders.";
    pub const OBJ: &str = "Wavefront OBJ — simple geometry definition format widely supported by 3D tools.";
    pub const FBX: &str = "FilmBox — proprietary 3D exchange format by Autodesk with broad tool support.";
    pub const STL: &str = "STereoLithography — simple mesh format used for 3D printing.";
    pub const STEP: &str = "STandard for the Exchange of Product data — CAD interchange format.";
    pub const IGES: &str = "Initial Graphics Exchange Specification — older CAD interchange format.";
    pub const USD: &str = "Universal Scene Description — Pixar's open framework for 3D scene interchange.";
    pub const USDZ: &str = "USD zip — packaged USD assets for AR Quick Look on iOS.";
    pub const BLEND: &str = "Blender project — native file format for the Blender 3D creation suite.";
    pub const VRML: &str = "Virtual Reality Modeling Language — text-based 3D scene description.";
    pub const X3D: &str = "Extensible 3D — successor to VRML for 3D graphics on the web.";
}

impl ConstantTrait for ModelDescription {
    fn kind(&self) -> &'static str {
        "ModelDescription"
    }
}


impl MimeConstantTrait for ModelDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!ModelDescription::GLTF.is_empty());
        assert!(!ModelDescription::STL.is_empty());
    }
}
