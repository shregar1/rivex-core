//! Compiled-in HTML templates for the API docs UI and server health page.
//!
//! Each function takes branding parameters (title, logo, description, etc.)
//! and returns a fully rendered HTML string. The design language mirrors
//! the Rivex website: Inter + SF Mono typography, monochrome palette with
//! orange (#f97316) accent, large editorial layout, dark-mode support.
//!
//! CSS / JS / favicon assets live in the `rivex-scripts` crate and are
//! `include_str!`'d into the binary at compile time.

/// Render the branded OpenAPI docs page.
///
/// Accepts the user's app title, OpenAPI spec URL, an optional logo URL,
/// and an optional short description shown beneath the title.
pub fn render_docs_html(
    title: &str,
    openapi_url: &str,
    logo_url: Option<&str>,
    description: Option<&str>,
    favicon_url: Option<&str>,
) -> String {
    let esc_title = html_escape(title);
    let esc_url = html_escape(openapi_url);
    let desc_block = description
        .map(|d| format!(r#"<p class="subtitle">{}</p>"#, html_escape(d)))
        .unwrap_or_default();
    let logo_block = logo_url
        .map(|u| {
            format!(
                r#"<img src="{}" alt="" class="brand-logo">"#,
                html_escape(u)
            )
        })
        .unwrap_or_default();
    let favicon_tag = favicon_url
        .map(|u| format!(r#"<link rel="icon" href="{}">"#, html_escape(u)))
        .unwrap_or_else(rivex_scripts::favicon_link_tag);

    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<title>{esc_title} — API</title>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
{favicon_tag}
<style>{docs_css}</style>
</head>
<body>
<main class="shell">
<header class="topbar">
<div class="brand-row">{logo_block}<span class="brand">RIVE<span class="accent">X</span></span></div>
<nav class="links">
<a href="{esc_url}" class="link-pill">OpenAPI JSON</a>
<a href="#endpoints" class="link-pill">Endpoints</a>
<a href="#schemas" class="link-pill">Schemas</a>
<button id="theme-toggle" class="theme-btn" aria-label="Toggle dark mode"><svg class="icon-sun" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="5"/><path d="M12 1v2M12 21v2M4.22 4.22l1.42 1.42M18.36 18.36l1.42 1.42M1 12h2M21 12h2M4.22 19.78l1.42-1.42M18.36 5.64l1.42-1.42"/></svg><svg class="icon-moon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg></button>
</nav>
</header>
<section class="hero">
<div>
<h1>{esc_title}</h1>
{desc_block}
</div>
<div class="meta-grid">
<div class="meta-item"><span class="label">Version</span><span class="value" id="api-version">—</span></div>
<div class="meta-item"><span class="label">Spec</span><span class="value" id="spec-version">—</span></div>
<div class="meta-item"><span class="label">Source</span><span class="value"><a href="{esc_url}" class="meta-link">{esc_url}</a></span></div>
</div>
</section>
<section class="layout">
<aside class="sidebar">
<input id="search" class="search" type="search" placeholder="Filter endpoints…" autocomplete="off">
<div class="nav-title">Routes</div>
<nav id="route-nav" class="nav-list"></nav>
</aside>
<div class="content">
<section id="endpoints">
<div class="section-head"><h2>Endpoints</h2><div class="count" id="endpoint-count">0 routes</div></div>
<div id="endpoint-list"><div class="empty">Loading endpoints…</div></div>
</section>
<section id="schemas" style="margin-top:clamp(44px,6vw,90px)">
<div class="section-head"><h2>Schemas</h2><div class="count" id="schema-count">0 models</div></div>
<div id="schema-list"></div>
</section>
</div>
</section>
<footer class="doc-footer"><span>RIVE<span class="accent">X</span></span><span class="muted">Rust-powered web framework</span></footer>
</main>
<script>
const specUrl="{esc_url}";
{docs_js}
</script>
</body>
</html>"##,
        docs_css = rivex_scripts::DOCS_CSS,
        docs_js = rivex_scripts::DOCS_JS,
    )
}

/// Render the ReDoc alternative docs page.
pub fn render_redoc_html(title: &str, openapi_url: &str, favicon_url: Option<&str>) -> String {
    let esc_title = html_escape(title);
    let esc_url = html_escape(openapi_url);
    let favicon_tag = favicon_url
        .map(|u| format!(r#"<link rel="icon" href="{}">"#, html_escape(u)))
        .unwrap_or_else(rivex_scripts::favicon_link_tag);

    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<title>{esc_title} — ReDoc</title>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
{favicon_tag}
<style>{redoc_css}</style>
</head>
<body>
<redoc spec-url="{esc_url}"></redoc>
<script src="https://cdn.redoc.ly/redoc/latest/bundles/redoc.standalone.js"></script>
</body>
</html>"##,
        redoc_css = rivex_scripts::REDOC_CSS,
    )
}

/// Render the server health / status page shown at `/`.
///
/// Shows a minimal branded page with the Rivex logo, server status,
/// uptime info, and a link to the docs.
pub fn render_health_html(
    title: &str,
    version: &str,
    docs_url: Option<&str>,
    favicon_url: Option<&str>,
) -> String {
    let esc_title = html_escape(title);
    let esc_version = html_escape(version);
    let favicon_tag = favicon_url
        .map(|u| format!(r#"<link rel="icon" href="{}">"#, html_escape(u)))
        .unwrap_or_else(rivex_scripts::favicon_link_tag);
    let docs_row = docs_url
        .map(|u| format!(r#"<div class="info-row"><span class="label">Docs</span><a href="{}" class="value link">{}</a></div>"#, html_escape(u), html_escape(u)))
        .unwrap_or_default();

    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<title>{esc_title}</title>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
{favicon_tag}
<style>{health_css}</style>
</head>
<body>
<main class="shell">
<div class="center">
<div class="logo">RIVE<span class="accent">X</span></div>
<div class="status"><div class="pulse-ring"><div class="pulse-dot"></div></div><span class="status-text">Operational</span></div>
<div class="curl">curl <span id="curl-url"></span> — <span id="uptime">0s</span></div>
</div>
<button class="info-btn" id="info-btn" aria-label="Info"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><circle cx="12" cy="8" r=".5" fill="currentColor"/></svg></button>
<button class="theme-btn" id="theme-btn" aria-label="Toggle theme"><svg class="icon-sun" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="5"/><path d="M12 1v2M12 21v2M4.22 4.22l1.42 1.42M18.36 18.36l1.42 1.42M1 12h2M21 12h2M4.22 19.78l1.42-1.42M18.36 5.64l1.42-1.42"/></svg><svg class="icon-moon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M21 12.79A9 9 0 1111.21 3 7 7 0 0021 12.79z"/></svg></button>
<div class="drawer" id="drawer">
<div class="drawer-head"><span class="drawer-title">Service Info</span><button class="close-btn" id="close-btn" aria-label="Close">&times;</button></div>
<div class="info-grid">
<div class="info-row"><span class="label">Service</span><span class="value">{esc_title}</span></div>
<div class="info-row"><span class="label">Version</span><span class="value">{esc_version}</span></div>
<div class="info-row"><span class="label">Runtime</span><span class="value">Rust + Python</span></div>
<div class="info-row"><span class="label">Uptime</span><span class="value" id="uptime2">0s</span></div>
{docs_row}
</div>
</div>
<div class="overlay" id="overlay"></div>
</main>
<script>
{health_js}
</script>
</body>
</html>"##,
        health_css = rivex_scripts::HEALTH_CSS,
        health_js = rivex_scripts::HEALTH_JS,
    )
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docs_html_contains_title() {
        let html = render_docs_html("My API", "/openapi.json", None, None, None);
        assert!(html.contains("My API"));
        assert!(html.contains("/openapi.json"));
        assert!(html.contains("RIVE<span class=\"accent\">X</span>"));
    }

    #[test]
    fn docs_html_with_logo() {
        let html = render_docs_html(
            "Test",
            "/spec.json",
            Some("/logo.png"),
            Some("A cool API"),
            None,
        );
        assert!(html.contains(r#"<img src="/logo.png""#));
        assert!(html.contains("A cool API"));
    }

    #[test]
    fn health_html_has_pulse() {
        let html = render_health_html("My Service", "1.0.0", Some("/docs"), None);
        assert!(html.contains("Operational"));
        assert!(html.contains("pulse-ring"));
        assert!(html.contains("/docs"));
        assert!(html.contains("info-btn"));
        assert!(html.contains("theme-btn"));
    }

    #[test]
    fn html_escape_works() {
        assert_eq!(html_escape("<script>"), "&lt;script&gt;");
        assert_eq!(html_escape(r#"a"b"#), "a&quot;b");
    }

    #[test]
    fn redoc_html_basic() {
        let html = render_redoc_html("Test API", "/openapi.json", None);
        assert!(html.contains("redoc"));
        assert!(html.contains("/openapi.json"));
    }
}
