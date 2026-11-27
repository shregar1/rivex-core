//! Static-file serving utilities (MIME detection, file reading,
//! traversal-safe path resolution).

use std::path::{Path, PathBuf};

use bytes::Bytes;

use crate::abstraction::UtilityTrait;

/// Static-file serving utility facade.
pub struct StaticFile;

impl StaticFile {
    /// Guess the MIME type from a file's extension. Falls back to
    /// `application/octet-stream` for unknown / missing
    /// extensions.
    pub fn mime_from_path(path: &Path) -> &'static str {
        match path.extension().and_then(|e| e.to_str()) {
            Some("html") | Some("htm") => "text/html; charset=utf-8",
            Some("css") => "text/css; charset=utf-8",
            Some("js") | Some("mjs") => "application/javascript; charset=utf-8",
            Some("json") => "application/json",
            Some("xml") => "application/xml",
            Some("txt") => "text/plain; charset=utf-8",
            Some("csv") => "text/csv",
            Some("svg") => "image/svg+xml",
            Some("png") => "image/png",
            Some("jpg") | Some("jpeg") => "image/jpeg",
            Some("gif") => "image/gif",
            Some("webp") => "image/webp",
            Some("ico") => "image/x-icon",
            Some("avif") => "image/avif",
            Some("woff") => "font/woff",
            Some("woff2") => "font/woff2",
            Some("ttf") => "font/ttf",
            Some("otf") => "font/otf",
            Some("pdf") => "application/pdf",
            Some("zip") => "application/zip",
            Some("gz") | Some("tgz") => "application/gzip",
            Some("wasm") => "application/wasm",
            Some("mp4") => "video/mp4",
            Some("webm") => "video/webm",
            Some("mp3") => "audio/mpeg",
            Some("ogg") => "audio/ogg",
            Some("wav") => "audio/wav",
            Some("yaml") | Some("yml") => "text/yaml",
            Some("toml") => "application/toml",
            Some("md") => "text/markdown; charset=utf-8",
            _ => "application/octet-stream",
        }
    }

    /// Read a regular file and return its contents, MIME type,
    /// and size. Returns `None` if the file doesn't exist or is
    /// not a regular file.
    pub fn read_file(path: &Path) -> Option<(Bytes, &'static str, u64)> {
        if !path.is_file() {
            return None;
        }
        let data = std::fs::read(path).ok()?;
        let len = data.len() as u64;
        let mime = Self::mime_from_path(path);
        Some((Bytes::from(data), mime, len))
    }

    /// Resolve a request path against a directory, preventing
    /// traversal attacks. Returns the canonical path if valid
    /// and inside `directory`; `None` if traversal was detected
    /// or the file is missing.
    pub fn resolve_path(directory: &Path, request_path: &str) -> Option<PathBuf> {
        let request_path = request_path.trim_start_matches('/');
        let candidate = directory.join(request_path);
        let canonical = candidate.canonicalize().ok()?;
        let dir_canonical = directory.canonicalize().ok()?;
        if canonical.starts_with(&dir_canonical) {
            Some(canonical)
        } else {
            None
        }
    }
}

impl UtilityTrait for StaticFile {
    fn utility_kind(&self) -> &'static str {
        "static_file"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn mime_html() {
        assert_eq!(
            StaticFile::mime_from_path(Path::new("index.html")),
            "text/html; charset=utf-8"
        );
    }

    #[test]
    fn mime_css() {
        assert_eq!(
            StaticFile::mime_from_path(Path::new("style.css")),
            "text/css; charset=utf-8"
        );
    }

    #[test]
    fn mime_js() {
        assert_eq!(
            StaticFile::mime_from_path(Path::new("app.js")),
            "application/javascript; charset=utf-8"
        );
    }

    #[test]
    fn mime_json() {
        assert_eq!(StaticFile::mime_from_path(Path::new("data.json")), "application/json");
    }

    #[test]
    fn mime_png() {
        assert_eq!(StaticFile::mime_from_path(Path::new("logo.png")), "image/png");
    }

    #[test]
    fn mime_unknown() {
        assert_eq!(
            StaticFile::mime_from_path(Path::new("file.xyz")),
            "application/octet-stream"
        );
    }

    #[test]
    fn mime_no_extension() {
        assert_eq!(
            StaticFile::mime_from_path(Path::new("Makefile")),
            "application/octet-stream"
        );
    }

    #[test]
    fn utility_kind() {
        assert_eq!(StaticFile.utility_kind(), "static_file");
    }
}
