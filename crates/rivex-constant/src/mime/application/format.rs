use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct ApplicationFormat;

impl ApplicationFormat {
    pub const WASM: &str = "wasm";
    pub const EXE: &str = "exe";
    pub const MSI: &str = "msi";
    pub const DLL: &str = "dll";
    pub const APP: &str = "app";
    pub const DEB: &str = "deb";
    pub const RPM: &str = "rpm";
    pub const APK: &str = "apk";
    pub const AAB: &str = "aab";
    pub const IPA: &str = "ipa";
    pub const JAR: &str = "jar";
    pub const WAR: &str = "war";
    pub const EAR: &str = "ear";
    pub const WHL: &str = "whl";
    pub const EGG: &str = "egg";
    pub const GEM: &str = "gem";
    pub const NPM: &str = "npm";
    pub const APPIMAGE: &str = "appimage";
    pub const SNAP: &str = "snap";
    pub const FLATPAK: &str = "flatpak";
    pub const BIN: &str = "bin";
}

impl ConstantTrait for ApplicationFormat {
    fn kind(&self) -> &'static str {
        "ApplicationFormat"
    }
}


impl MimeConstantTrait for ApplicationFormat {
    fn mime_kind(&self) -> &'static str {
        "format"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_application_formats() {
        assert_eq!(ApplicationFormat::WASM, "wasm");
        assert_eq!(ApplicationFormat::EXE, "exe");
        assert_eq!(ApplicationFormat::JAR, "jar");
    }
}
