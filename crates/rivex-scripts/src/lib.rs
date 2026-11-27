//! Static CSS / JS / HTML assets for the Rivex embedded UI.
//!
//! Each constant is `include_str!`'d at compile time from the
//! matching file under `css/`, `js/`, or `html/`. Keep this crate
//! dependency-free so it can be reused from any Rivex sub-crate
//! (HTTP, FFI, N-API, Python) without pulling in unrelated deps.

/// CSS for the Swagger-style API docs page (`render_docs_html`).
pub const DOCS_CSS: &str = include_str!("../css/docs.css");

/// OpenAPI rendering JavaScript for the API docs page
/// (`render_docs_html`).
pub const DOCS_JS: &str = include_str!("../js/docs.js");

/// CSS for the server health / status page
/// (`render_health_html`).
pub const HEALTH_CSS: &str = include_str!("../css/health.css");

/// Uptime ticker + drawer + theme-toggle JavaScript for the
/// health page (`render_health_html`).
pub const HEALTH_JS: &str = include_str!("../js/health.js");

/// Minimal CSS for the ReDoc alternative docs page
/// (`render_redoc_html`).
pub const REDOC_CSS: &str = include_str!("../css/redoc.css");

/// Inline SVG favicon (the "RX" mark) used when the host app
/// doesn't supply a `favicon_url`. Wrap with [`favicon_link_tag`]
/// to embed it in a `<link rel="icon">` data URI.
pub const FAVICON_SVG: &str = include_str!("../html/favicon.svg");

/// Build a `<link rel="icon" href="data:image/svg+xml,...">` tag
/// from the raw SVG in [`FAVICON_SVG`]. Minimal percent-encoding
/// for the few characters that would otherwise break a data URI.
pub fn favicon_link_tag() -> String {
    let encoded = FAVICON_SVG
        .replace('#', "%23")
        .replace('<', "%3C")
        .replace('>', "%3E")
        .replace('"', "'")
        .replace(' ', "%20");
    format!(r#"<link rel="icon" href="data:image/svg+xml,{encoded}">"#)
}
