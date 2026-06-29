//! Compiled-in HTML templates for the API docs UI and server health page.
//!
//! Each function takes branding parameters (title, logo, description, etc.)
//! and returns a fully rendered HTML string. The design language mirrors
//! the Rivex website: Inter + SF Mono typography, monochrome palette with
//! orange (#f97316) accent, large editorial layout, dark-mode support.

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
        .unwrap_or_else(|| FAVICON_SVG_TAG.to_string());

    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<title>{esc_title} — API</title>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
{favicon_tag}
<style>{DOCS_CSS}</style>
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
{DOCS_JS}
</script>
</body>
</html>"##
    )
}

/// Render the ReDoc alternative docs page.
pub fn render_redoc_html(title: &str, openapi_url: &str, favicon_url: Option<&str>) -> String {
    let esc_title = html_escape(title);
    let esc_url = html_escape(openapi_url);
    let favicon_tag = favicon_url
        .map(|u| format!(r#"<link rel="icon" href="{}">"#, html_escape(u)))
        .unwrap_or_else(|| FAVICON_SVG_TAG.to_string());

    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
<title>{esc_title} — ReDoc</title>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
{favicon_tag}
<style>{REDOC_CSS}</style>
</head>
<body>
<redoc spec-url="{esc_url}"></redoc>
<script src="https://cdn.redoc.ly/redoc/latest/bundles/redoc.standalone.js"></script>
</body>
</html>"##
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
        .unwrap_or_else(|| FAVICON_SVG_TAG.to_string());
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
<style>{HEALTH_CSS}</style>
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
const t0=Date.now();
function fmt(ms){{const s=Math.floor(ms/1000),m=Math.floor(s/60),h=Math.floor(m/60),d=Math.floor(h/24);if(d>0)return d+"d "+h%24+"h "+m%60+"m";if(h>0)return h+"h "+m%60+"m "+s%60+"s";if(m>0)return m+"m "+s%60+"s";return s+"s"}}
document.getElementById("curl-url").textContent=location.origin;
setInterval(()=>{{const t=fmt(Date.now()-t0);document.getElementById("uptime").textContent=t;const u2=document.getElementById("uptime2");if(u2)u2.textContent=t}},1000);
(()=>{{
const dr=document.getElementById("drawer"),ov=document.getElementById("overlay");
document.getElementById("info-btn").onclick=()=>{{dr.classList.add("open");ov.classList.add("open")}};
document.getElementById("close-btn").onclick=()=>{{dr.classList.remove("open");ov.classList.remove("open")}};
ov.onclick=()=>{{dr.classList.remove("open");ov.classList.remove("open")}};
const html=document.documentElement;
const q=window.matchMedia("(prefers-color-scheme:dark)");
if(q.matches)html.classList.add("dark");
document.getElementById("theme-btn").onclick=()=>{{html.classList.toggle("dark")}};
}})();
</script>
</body>
</html>"##
    )
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

const FAVICON_SVG_TAG: &str = r#"<link rel="icon" href="data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100'><text y='.9em' font-size='80' font-family='monospace' font-weight='900'>RX</text></svg>">"#;

const DOCS_CSS: &str = r##"
:root{--bg:#ffffff;--fg:#000000;--muted:#666666;--line:#e4e4e7;--soft:#f4f4f5;--accent:#f97316;--glass:rgb(255 255 255/70%);--mono:"SF Mono","Fira Code","JetBrains Mono",Consolas,monospace;--sans:Inter,ui-sans-serif,system-ui,-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif;--radius:8px}
.dark{--bg:#09090b;--fg:#ffffff;--muted:#a1a1aa;--line:#27272a;--soft:#18181b;--glass:rgb(9 9 11/70%)}
*{box-sizing:border-box;margin:0}
html{scroll-behavior:smooth}
body{background:var(--bg);color:var(--fg);font-family:var(--sans);line-height:1.45;-webkit-font-smoothing:antialiased;transition:background .3s,color .3s}
a{color:inherit;text-decoration:none}
button,input{font:inherit}

.shell{min-height:100vh;width:min(100%,1680px);margin:0 auto;padding:0 clamp(18px,3.5vw,64px)}
.topbar{display:flex;justify-content:space-between;align-items:center;min-height:68px;border-bottom:1px solid var(--line);transition:border-color .3s}
.brand-row{display:flex;align-items:center;gap:12px}
.brand-logo{height:28px;width:auto}
.brand{font-family:var(--mono);font-size:14px;font-weight:900;letter-spacing:.04em;text-transform:uppercase}
.accent{color:var(--accent)}
.links{display:flex;align-items:center;gap:8px}
.link-pill{font-family:var(--mono);font-size:11px;font-weight:600;text-transform:uppercase;letter-spacing:.04em;color:var(--muted);border:1px solid var(--line);border-radius:999px;padding:6px 14px;transition:all .2s}
.link-pill:hover{color:var(--fg);border-color:var(--fg)}
.theme-btn{display:flex;align-items:center;justify-content:center;width:34px;height:34px;border:1px solid var(--line);border-radius:999px;background:transparent;color:var(--muted);cursor:pointer;transition:all .2s}
.theme-btn:hover{color:var(--fg);border-color:var(--fg)}
.theme-btn svg{width:15px;height:15px}
.dark .icon-sun{display:inline}
.dark .icon-moon{display:none}
.icon-sun{display:none}
.icon-moon{display:inline}

.hero{display:grid;grid-template-columns:minmax(0,1.15fr) minmax(280px,.85fr);gap:clamp(32px,6vw,96px);border-bottom:1px solid var(--line);padding:clamp(42px,7vw,100px) 0;transition:border-color .3s}
h1{max-width:1100px;font-size:clamp(58px,11vw,168px);font-weight:800;line-height:.86;letter-spacing:-.02em;text-transform:uppercase;overflow-wrap:anywhere}
.subtitle{max-width:760px;margin-top:clamp(18px,2vw,28px);color:var(--muted);font-size:clamp(17px,1.8vw,26px);line-height:1.3}
.meta-grid{align-self:end;display:grid;gap:1px;border:1px solid var(--line);border-radius:var(--radius);overflow:hidden;background:var(--line);transition:border-color .3s}
.meta-item{display:grid;grid-template-columns:88px minmax(0,1fr);gap:16px;background:var(--bg);padding:16px 18px;transition:background .3s}
.label{font-family:var(--mono);font-size:11px;font-weight:700;text-transform:uppercase;color:var(--muted)}
.value{min-width:0;overflow-wrap:anywhere;font-family:var(--mono);font-size:13px}
.meta-link{color:var(--muted);border-bottom:1px solid transparent;transition:all .2s}
.meta-link:hover{color:var(--fg);border-color:var(--fg)}

.layout{display:grid;grid-template-columns:280px minmax(0,1fr);gap:clamp(28px,5vw,82px);padding-top:clamp(34px,5vw,72px)}
.sidebar{position:sticky;top:24px;height:fit-content;border-right:1px solid var(--line);padding-right:24px;transition:border-color .3s}
.search{width:100%;border:1px solid var(--line);border-radius:var(--radius);background:var(--bg);color:var(--fg);outline:none;padding:10px 14px;font-size:13px;transition:border-color .2s}
.search:focus{border-color:var(--fg)}
.search::placeholder{color:var(--muted)}
.nav-title{margin:20px 0 8px;font-family:var(--mono);font-size:11px;font-weight:700;text-transform:uppercase;color:var(--muted)}
.nav-list{display:grid;gap:2px;max-height:calc(100vh - 190px);overflow:auto;padding-right:6px}
.nav-link{display:grid;grid-template-columns:54px 1fr;gap:8px;border-radius:6px;color:var(--muted);font-family:var(--mono);font-size:12px;padding:8px 10px;transition:all .15s}
.nav-link:hover{background:var(--soft);color:var(--fg)}
.content{min-width:0}
.section-head{display:flex;align-items:end;justify-content:space-between;gap:20px;border-bottom:1px solid var(--line);margin-bottom:18px;padding-bottom:18px;transition:border-color .3s}
h2{font-size:clamp(34px,5vw,72px);font-weight:800;line-height:.95;text-transform:uppercase}
.count{font-family:var(--mono);font-size:12px;color:var(--muted);text-transform:uppercase;white-space:nowrap}

.endpoint{border-bottom:1px solid var(--line);padding:22px 0;transition:border-color .3s}
.endpoint[hidden]{display:none}
.endpoint-header{display:grid;grid-template-columns:74px minmax(0,1fr) auto;align-items:center;gap:16px}
.method{font-family:var(--mono);font-size:12px;font-weight:800;text-align:center;padding:7px 0;border-radius:6px;text-transform:uppercase}
.method-get{background:#dcfce7;color:#166534}.dark .method-get{background:#14532d;color:#86efac}
.method-post{background:#dbeafe;color:#1e40af}.dark .method-post{background:#1e3a5f;color:#93c5fd}
.method-put{background:#fef3c7;color:#92400e}.dark .method-put{background:#78350f;color:#fde68a}
.method-patch{background:#f3e8ff;color:#6b21a8}.dark .method-patch{background:#581c87;color:#d8b4fe}
.method-delete{background:#fee2e2;color:#991b1b}.dark .method-delete{background:#7f1d1d;color:#fca5a5}
.method-head,.method-options,.method-trace,.method-model{background:var(--soft);color:var(--muted)}
.path{min-width:0;overflow-wrap:anywhere;font-family:var(--mono);font-size:clamp(16px,1.8vw,24px);font-weight:700}
.tag{font-family:var(--mono);font-size:11px;border:1px solid var(--line);border-radius:999px;color:var(--muted);padding:5px 10px;text-transform:uppercase;transition:border-color .3s}
.summary{margin:12px 0 0 90px;color:var(--muted);line-height:1.5;font-size:15px}
details{margin:16px 0 0 90px;border:1px solid var(--line);border-radius:var(--radius);background:var(--bg);overflow:hidden;transition:border-color .3s}
summary{cursor:pointer;list-style:none;padding:12px 16px;font-family:var(--mono);font-size:12px;font-weight:700;text-transform:uppercase;transition:background .15s}
summary::-webkit-details-marker{display:none}
details[open] summary{border-bottom:1px solid var(--line);background:var(--soft)}
.detail-body{display:grid;gap:18px;padding:18px}
.subhead{margin:0 0 8px;font-family:var(--mono);font-size:12px;font-weight:700;text-transform:uppercase}
.table{width:100%;border-collapse:collapse;font-size:14px}
.table th,.table td{border-bottom:1px solid var(--line);padding:10px 8px;text-align:left;vertical-align:top;transition:border-color .3s}
.table th{color:var(--muted);font-family:var(--mono);font-size:11px;text-transform:uppercase}
code,pre{font-family:var(--mono);font-size:12px}
pre{overflow:auto;border:1px solid var(--line);border-radius:var(--radius);background:var(--soft);padding:14px;line-height:1.6;transition:all .3s}
.empty,.error{border:1px solid var(--line);border-radius:var(--radius);background:var(--soft);color:var(--muted);padding:24px;transition:all .3s}
.error{border-color:var(--accent);color:var(--fg)}
.muted{color:var(--muted)}

.doc-footer{display:flex;align-items:center;justify-content:space-between;gap:16px;border-top:1px solid var(--line);margin-top:clamp(44px,6vw,90px);padding:clamp(24px,3vw,40px) 0;font-family:var(--mono);font-size:13px;transition:border-color .3s}

@media(max-width:900px){
.topbar,.section-head{align-items:start;flex-direction:column}
.hero,.layout{grid-template-columns:1fr}
.sidebar{position:static;border-right:0;border-bottom:1px solid var(--line);padding:0 0 24px}
.nav-list{max-height:260px}
.endpoint-header{grid-template-columns:68px minmax(0,1fr)}
.tag{grid-column:2;width:fit-content}
.summary,details{margin-left:0}
}
"##;

const DOCS_JS: &str = r##"
const mo=["get","post","put","patch","delete","head","options","trace"];
const ml={get:"GET",post:"POST",put:"PUT",patch:"PATCH",delete:"DELETE",head:"HEAD",options:"OPTIONS",trace:"TRACE"};
const mc={GET:"method-get",POST:"method-post",PUT:"method-put",PATCH:"method-patch",DELETE:"method-delete",HEAD:"method-head",OPTIONS:"method-options",TRACE:"method-trace",MODEL:"method-model"};
const esc=v=>String(v??"").replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;").replace(/"/g,"&quot;").replace(/'/g,"&#39;");
const sn=s=>{if(!s)return"any";if(s.$ref)return s.$ref.split("/").pop();if(s.type)return s.format?s.type+":"+s.format:s.type;if(s.anyOf)return s.anyOf.map(sn).join(" | ");if(s.oneOf)return s.oneOf.map(sn).join(" | ");return"object"};
const pretty=v=>esc(JSON.stringify(v,null,2));
const slug=(m,p)=>(m+"-"+p).replace(/[^a-z0-9]+/gi,"-").replace(/^-|-$/g,"").toLowerCase();

function renderParams(ps=[]){if(!ps.length)return"";const r=ps.map(p=>`<tr><td><code>${esc(p.name)}</code></td><td>${esc(p.in)}</td><td>${p.required?"yes":"no"}</td><td><code>${esc(sn(p.schema))}</code></td></tr>`).join("");return`<div><p class="subhead">Parameters</p><table class="table"><thead><tr><th>Name</th><th>In</th><th>Required</th><th>Schema</th></tr></thead><tbody>${r}</tbody></table></div>`}
function renderBody(rb){if(!rb)return"";return`<div><p class="subhead">Request Body</p><pre>${pretty(rb.content||rb)}</pre></div>`}
function renderResps(rs={}){const r=Object.entries(rs).map(([s,re])=>`<tr><td><code>${esc(s)}</code></td><td>${esc(re.description||"")}</td><td><code>${esc(sn(re.content?.["application/json"]?.schema))}</code></td></tr>`).join("");return`<div><p class="subhead">Responses</p><table class="table"><thead><tr><th>Status</th><th>Description</th><th>Schema</th></tr></thead><tbody>${r||'<tr><td colspan="3">No responses documented.</td></tr>'}</tbody></table></div>`}
function renderEndpoint(e){const tag=e.tags?.[0]||"",sum=e.summary||e.operationId||"";const d=[renderParams(e.parameters),renderBody(e.requestBody),renderResps(e.responses),e.description?`<div><p class="subhead">Description</p><p>${esc(e.description)}</p></div>`:""].join("");return`<article class="endpoint" id="${e.id}" data-search="${esc(e.search)}"><div class="endpoint-header"><span class="method ${mc[e.method]||""}">${e.method}</span><span class="path">${esc(e.path)}</span>${tag?`<span class="tag">${esc(tag)}</span>`:""}</div>${sum?`<p class="summary">${esc(sum)}</p>`:""}<details><summary>Inspect contract</summary><div class="detail-body">${d}</div></details></article>`}
function renderSchemas(schemas={}){const e=Object.entries(schemas);document.getElementById("schema-count").textContent=e.length+" models";document.getElementById("schema-list").innerHTML=e.length?e.map(([n,s])=>`<article class="endpoint"><div class="endpoint-header"><span class="method method-model">MODEL</span><span class="path">${esc(n)}</span></div><details><summary>Inspect schema</summary><div class="detail-body"><pre>${pretty(s)}</pre></div></details></article>`).join(""):'<div class="empty">No component schemas in this API.</div>'}
function flatten(spec){const eps=[];Object.entries(spec.paths||{}).forEach(([p,ms])=>{mo.forEach(m=>{const op=ms[m];if(!op)return;const l=ml[m]||m.toUpperCase();eps.push({...op,method:l,path:p,id:slug(l,p),search:(l+" "+p+" "+(op.summary||"")+" "+(op.tags||[]).join(" ")).toLowerCase()})})});return eps}
function bindSearch(){const s=document.getElementById("search"),c=document.getElementById("endpoint-count");s.addEventListener("input",()=>{const n=s.value.trim().toLowerCase();let v=0;document.querySelectorAll(".endpoint[data-search]").forEach(el=>{const ok=!n||el.dataset.search.includes(n);el.hidden=!ok;if(ok)v++});c.textContent=v+" routes"})}

// dark mode toggle
(()=>{const q=window.matchMedia("(prefers-color-scheme:dark)");if(q.matches)document.documentElement.classList.add("dark");document.getElementById("theme-toggle").addEventListener("click",()=>{document.documentElement.classList.toggle("dark")})})();

(async()=>{try{const r=await fetch(specUrl);if(!r.ok)throw new Error("Failed to load "+specUrl);const spec=await r.json();const eps=flatten(spec);document.getElementById("api-version").textContent=spec.info?.version||"—";document.getElementById("spec-version").textContent=spec.openapi||"—";document.getElementById("endpoint-count").textContent=eps.length+" routes";document.getElementById("route-nav").innerHTML=eps.length?eps.map(e=>`<a class="nav-link" href="#${e.id}"><span>${e.method}</span><span>${esc(e.path)}</span></a>`).join(""):'<div class="empty">No routes.</div>';document.getElementById("endpoint-list").innerHTML=eps.length?eps.map(renderEndpoint).join(""):'<div class="empty">No endpoints in this schema.</div>';renderSchemas(spec.components?.schemas||{});bindSearch()}catch(e){document.getElementById("endpoint-list").innerHTML=`<div class="error">${esc(e.message)}</div>`}})();
"##;

const HEALTH_CSS: &str = r##"
:root{--bg:#ffffff;--fg:#000000;--muted:#a1a1aa;--line:#e4e4e7;--soft:#f4f4f5;--accent:#f97316;--green:#22c55e;--mono:"SF Mono","Fira Code","JetBrains Mono",Consolas,monospace;--sans:Inter,ui-sans-serif,system-ui,-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif}
.dark{--bg:#09090b;--fg:#ffffff;--muted:#52525b;--line:#27272a;--soft:#18181b;--green:#4ade80}
*{box-sizing:border-box;margin:0}
body{min-height:100vh;background:var(--bg);color:var(--fg);font-family:var(--sans);-webkit-font-smoothing:antialiased;transition:background .3s,color .3s}

.shell{min-height:100vh;display:flex;align-items:center;justify-content:center}
.center{text-align:center}
.logo{font-family:var(--mono);font-size:clamp(80px,18vw,180px);font-weight:900;letter-spacing:-.04em;line-height:1;user-select:none}
.accent{color:var(--accent)}
.status{display:flex;align-items:center;justify-content:center;gap:10px;margin-top:clamp(18px,3vw,32px)}
.pulse-ring{position:relative;width:10px;height:10px}
.pulse-dot{position:absolute;inset:1px;border-radius:50%;background:var(--green)}
.pulse-ring::before{content:"";position:absolute;inset:0;border-radius:50%;background:var(--green);animation:pulse 2s ease-out infinite;opacity:0}
@keyframes pulse{0%{transform:scale(1);opacity:.55}100%{transform:scale(2.8);opacity:0}}
.status-text{font-family:var(--mono);font-size:13px;font-weight:700;text-transform:uppercase;letter-spacing:.08em;color:var(--green)}
.curl{font-family:var(--mono);font-size:12px;color:var(--muted);margin-top:14px;letter-spacing:.02em}

.info-btn{position:fixed;bottom:24px;left:24px;width:40px;height:40px;border-radius:50%;border:1px solid var(--line);background:var(--bg);color:var(--muted);cursor:pointer;display:flex;align-items:center;justify-content:center;transition:all .2s;z-index:10}
.info-btn svg{width:18px;height:18px}
.info-btn:hover{color:var(--fg);border-color:var(--fg)}

.theme-btn{position:fixed;bottom:24px;right:24px;width:40px;height:40px;border-radius:50%;border:1px solid var(--line);background:var(--bg);color:var(--muted);cursor:pointer;display:flex;align-items:center;justify-content:center;transition:all .2s;z-index:10}
.theme-btn svg{width:18px;height:18px;display:none}
.theme-btn:hover{color:var(--fg);border-color:var(--fg)}
:root .theme-btn .icon-sun{display:block}
.dark .theme-btn .icon-sun{display:none}
.dark .theme-btn .icon-moon{display:block}

.overlay{position:fixed;inset:0;background:rgba(0,0,0,.4);opacity:0;pointer-events:none;transition:opacity .3s;z-index:20}
.overlay.open{opacity:1;pointer-events:auto}
.drawer{position:fixed;bottom:0;left:0;width:min(100%,400px);background:var(--bg);border-top:1px solid var(--line);border-right:1px solid var(--line);border-radius:0 12px 0 0;padding:28px;transform:translateY(100%);transition:transform .3s cubic-bezier(.4,0,.2,1),background .3s;z-index:30}
.drawer.open{transform:translateY(0)}
.drawer-head{display:flex;justify-content:space-between;align-items:center;margin-bottom:20px}
.drawer-title{font-family:var(--mono);font-size:13px;font-weight:700;text-transform:uppercase;letter-spacing:.06em}
.close-btn{background:none;border:none;color:var(--muted);font-size:22px;cursor:pointer;padding:0 4px;line-height:1;transition:color .2s}
.close-btn:hover{color:var(--fg)}
.info-grid{display:grid;gap:1px;border:1px solid var(--line);border-radius:8px;overflow:hidden;background:var(--line)}
.info-row{display:grid;grid-template-columns:80px 1fr;gap:12px;background:var(--bg);padding:12px 16px;transition:background .3s}
.label{font-family:var(--mono);font-size:11px;font-weight:700;text-transform:uppercase;color:var(--muted)}
.value{font-family:var(--mono);font-size:13px;overflow-wrap:anywhere}
.link{color:var(--accent);text-decoration:none}
.link:hover{text-decoration:underline}
"##;

const REDOC_CSS: &str = r##"
body{margin:0;padding:0;font-family:Inter,ui-sans-serif,system-ui,sans-serif}
"##;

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
