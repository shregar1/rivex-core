use crate::abstraction::ConstantTrait;


use super::super::abstraction::MimeConstantTrait;

pub struct ApplicationDescription;

impl ApplicationDescription {
    pub const WASM: &str = "WebAssembly — portable binary instruction format executed in web browsers and other runtimes.";
    pub const EXE: &str = "Windows executable — native binary format for Windows applications.";
    pub const MSI: &str = "Windows Installer — installation package format for Windows.";
    pub const DEB: &str = "Debian package — installation package format used by Debian and Ubuntu.";
    pub const RPM: &str = "Red Hat Package Manager — installation package format used by RHEL, Fedora, CentOS.";
    pub const APK: &str = "Android Package — installation format for Android applications.";
    pub const AAB: &str = "Android App Bundle — publishing format for Android apps on Google Play.";
    pub const IPA: &str = "iOS App Store Package — installation format for iOS applications.";
    pub const JAR: &str = "Java Archive — packaged Java class files and resources.";
    pub const WAR: &str = "Web Application Archive — JAR packaged for servlet containers.";
    pub const JSON: &str = "JavaScript Object Notation — lightweight text-based data interchange format.";
    pub const SQL: &str = "SQL — structured query language script.";
    pub const GRAPHQL: &str = "GraphQL — query language for APIs.";
    pub const WEB_MANIFEST: &str = "Web App Manifest — JSON file describing a Progressive Web App.";
}

impl ConstantTrait for ApplicationDescription {
    fn kind(&self) -> &'static str {
        "ApplicationDescription"
    }
}


impl MimeConstantTrait for ApplicationDescription {
    fn mime_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!ApplicationDescription::WASM.is_empty());
        assert!(!ApplicationDescription::JAR.is_empty());
    }
}
