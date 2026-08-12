use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct ModelFormat;

impl ModelFormat {
    pub const GLTF: &str = "gltf";
    pub const GLB: &str = "glb";
    pub const OBJ: &str = "obj";
    pub const FBX: &str = "fbx";
    pub const DAE: &str = "dae";
    pub const STL: &str = "stl";
    pub const MF: &str = "3mf";
    pub const PLY: &str = "ply";
    pub const OFF: &str = "off";
    pub const AMF: &str = "amf";
    pub const STEP: &str = "step";
    pub const STP: &str = "stp";
    pub const IGES: &str = "iges";
    pub const IGS: &str = "igs";
    pub const BREP: &str = "brep";
    pub const DXF: &str = "dxf";
    pub const DWG: &str = "dwg";
    pub const IFC: &str = "ifc";
    pub const USD: &str = "usd";
    pub const USDA: &str = "usda";
    pub const USDC: &str = "usdc";
    pub const USDZ: &str = "usdz";
    pub const BLEND: &str = "blend";
    pub const ALEMBIC: &str = "abc";
    pub const VRML: &str = "wrl";
    pub const X3D: &str = "x3d";
}

impl ConstantTrait for ModelFormat {
    fn kind(&self) -> &'static str {
        "ModelFormat"
    }
}


impl MimeConstantTrait for ModelFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_formats() {
        assert_eq!(ModelFormat::GLTF, "gltf");
        assert_eq!(ModelFormat::GLB, "glb");
        assert_eq!(ModelFormat::OBJ, "obj");
    }
}
