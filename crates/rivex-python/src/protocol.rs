//! Protocol utilities — HTTP header parsing, URL decomposition, MIME sniffing,
//! WebSocket ping/pong framing, and GraphQL query parsing.
//!
//! All CPU-bound operations release the GIL via `py.allow_threads`.

use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict};

// =========================================================================
// HTTP Header Parser
// =========================================================================

/// Parse raw HTTP header bytes into a list of `(name, value)` tuples.
///
/// Input should be header lines terminated by `\r\n\r\n`.
/// Header names are lowercased for consistency.
#[pyfunction]
#[pyo3(signature = (raw))]
fn parse_raw_headers(py: Python<'_>, raw: Vec<u8>) -> PyResult<Vec<(String, String)>> {
    py.allow_threads(|| {
        let mut headers = [httparse::EMPTY_HEADER; 128];
        match httparse::parse_headers(&raw, &mut headers) {
            Ok(httparse::Status::Complete((_, parsed))) => Ok(parsed
                .iter()
                .map(|h| {
                    (
                        h.name.to_lowercase(),
                        String::from_utf8_lossy(h.value).to_string(),
                    )
                })
                .collect()),
            Ok(httparse::Status::Partial) => Err(pyo3::exceptions::PyValueError::new_err(
                "incomplete header data (missing \\r\\n\\r\\n terminator)",
            )),
            Err(e) => Err(pyo3::exceptions::PyValueError::new_err(e.to_string())),
        }
    })
}

/// Parse a structured header value (e.g. Content-Type) with parameters.
///
/// Example: `"text/html; charset=utf-8"` →
/// `{"media_type": "text/html", "charset": "utf-8"}`
#[pyfunction]
#[pyo3(signature = (value))]
fn parse_content_type(py: Python<'_>, value: String) -> PyResult<PyObject> {
    let parts: Vec<&str> = value.split(';').collect();
    let media_type = parts[0].trim().to_lowercase();

    let dict = PyDict::new_bound(py);
    dict.set_item("media_type", &media_type)?;

    for part in &parts[1..] {
        let part = part.trim();
        if let Some((key, val)) = part.split_once('=') {
            dict.set_item(key.trim().to_lowercase(), val.trim().trim_matches('"'))?;
        }
    }
    Ok(dict.into())
}

// =========================================================================
// URL Parser
// =========================================================================

/// Parse a URL into its components.
///
/// Returns a dict: `scheme`, `host`, `port`, `path`, `query`, `fragment`,
/// `username`, `password`, `params` (list of `(key, value)` tuples).
#[pyfunction]
#[pyo3(signature = (url_str))]
fn parse_url(py: Python<'_>, url_str: String) -> PyResult<PyObject> {
    let parsed = url::Url::parse(&url_str)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;

    let dict = PyDict::new_bound(py);
    dict.set_item("scheme", parsed.scheme())?;
    dict.set_item("host", parsed.host_str().unwrap_or(""))?;
    dict.set_item("port", parsed.port())?;
    dict.set_item("path", parsed.path())?;
    dict.set_item("query", parsed.query().unwrap_or(""))?;
    dict.set_item("fragment", parsed.fragment().unwrap_or(""))?;
    dict.set_item("username", parsed.username())?;
    dict.set_item("password", parsed.password().unwrap_or(""))?;

    let params: Vec<(String, String)> = parsed
        .query_pairs()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    dict.set_item("params", params)?;

    Ok(dict.into())
}

/// Build a URL from components.
#[pyfunction]
#[pyo3(signature = (scheme, host, port=None, path=None, query=None, fragment=None, username=None, password=None))]
fn build_url(
    py: Python<'_>,
    scheme: String,
    host: String,
    port: Option<u16>,
    path: Option<String>,
    query: Option<String>,
    fragment: Option<String>,
    username: Option<String>,
    password: Option<String>,
) -> PyResult<String> {
    py.allow_threads(|| {
        let mut result = format!("{}://", scheme);
        if let Some(ref user) = username {
            result.push_str(user);
            if let Some(ref pass) = password {
                result.push(':');
                result.push_str(pass);
            }
            result.push('@');
        }
        result.push_str(&host);
        if let Some(p) = port {
            result.push(':');
            result.push_str(&p.to_string());
        }
        result.push_str(path.as_deref().unwrap_or("/"));
        if let Some(ref q) = query {
            if !q.is_empty() {
                result.push('?');
                result.push_str(q);
            }
        }
        if let Some(ref f) = fragment {
            if !f.is_empty() {
                result.push('#');
                result.push_str(f);
            }
        }
        Ok(result)
    })
}

/// Resolve a relative URL against a base URL.
#[pyfunction]
#[pyo3(signature = (base, relative))]
fn resolve_url(py: Python<'_>, base: String, relative: String) -> PyResult<String> {
    py.allow_threads(|| {
        let base_url = url::Url::parse(&base)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        let resolved = base_url
            .join(&relative)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        Ok(resolved.to_string())
    })
}

// =========================================================================
// MIME Type Sniffing
// =========================================================================

/// Detect MIME type from the first bytes of a file (magic bytes).
///
/// Returns the MIME type string or `None` if unrecognised.
#[pyfunction]
#[pyo3(signature = (data))]
fn sniff_mime_type(py: Python<'_>, data: Vec<u8>) -> Option<String> {
    py.allow_threads(|| sniff_impl(&data).map(|s| s.to_string()))
}

fn sniff_impl(data: &[u8]) -> Option<&'static str> {
    if data.len() < 4 {
        return None;
    }
    // Images
    if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }
    if data.starts_with(b"\xff\xd8\xff") {
        return Some("image/jpeg");
    }
    if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        return Some("image/gif");
    }
    if data.len() >= 12 && data.starts_with(b"RIFF") && &data[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    if data.starts_with(b"BM") {
        return Some("image/bmp");
    }
    if data.starts_with(b"\x00\x00\x01\x00") {
        return Some("image/x-icon");
    }
    // AVIF / MP4 (ftyp at offset 4)
    if data.len() >= 12 && &data[4..8] == b"ftyp" {
        let brand = &data[8..12];
        if brand == b"avif" || brand == b"avis" {
            return Some("image/avif");
        }
        return Some("video/mp4");
    }
    // Documents
    if data.starts_with(b"%PDF") {
        return Some("application/pdf");
    }
    // Archives
    if data.starts_with(b"PK\x03\x04") {
        return Some("application/zip");
    }
    if data.starts_with(b"\x1f\x8b") {
        return Some("application/gzip");
    }
    if data.starts_with(b"\x52\x61\x72\x21") {
        return Some("application/vnd.rar");
    }
    if data.len() >= 6 && data.starts_with(b"\x37\x7a\xbc\xaf\x27\x1c") {
        return Some("application/x-7z-compressed");
    }
    // WebAssembly
    if data.starts_with(b"\x00asm") {
        return Some("application/wasm");
    }
    // Audio
    if data.starts_with(b"ID3")
        || data.starts_with(b"\xff\xfb")
        || data.starts_with(b"\xff\xf3")
    {
        return Some("audio/mpeg");
    }
    if data.starts_with(b"OggS") {
        return Some("audio/ogg");
    }
    if data.starts_with(b"fLaC") {
        return Some("audio/flac");
    }
    // RIFF variants
    if data.len() >= 12 && data.starts_with(b"RIFF") {
        if &data[8..12] == b"WAVE" {
            return Some("audio/wav");
        }
        if &data[8..12] == b"AVI " {
            return Some("video/x-msvideo");
        }
    }
    // WebM / MKV
    if data.starts_with(b"\x1aE\xdf\xa3") {
        return Some("video/webm");
    }
    // Executables
    if data.starts_with(b"\x7fELF") {
        return Some("application/x-elf");
    }
    if data.starts_with(b"\xcf\xfa\xed\xfe") || data.starts_with(b"\xca\xfe\xba\xbe") {
        return Some("application/x-mach-binary");
    }
    // Text heuristics
    if data.starts_with(b"<!DOCTYPE") || data.starts_with(b"<html") || data.starts_with(b"<HTML")
    {
        return Some("text/html");
    }
    if data.starts_with(b"<?xml") {
        return Some("application/xml");
    }
    None
}

/// Get MIME type for a file extension (e.g. `".json"` → `"application/json"`).
#[pyfunction]
#[pyo3(signature = (ext))]
fn mime_from_extension(py: Python<'_>, ext: String) -> Option<String> {
    py.allow_threads(|| lookup_mime(&ext).map(|s| s.to_string()))
}

/// Get common file extension for a MIME type (e.g. `"image/jpeg"` → `".jpg"`).
#[pyfunction]
#[pyo3(signature = (mime))]
fn extension_from_mime(py: Python<'_>, mime: String) -> Option<String> {
    py.allow_threads(|| lookup_ext(&mime).map(|s| s.to_string()))
}

fn lookup_mime(ext: &str) -> Option<&'static str> {
    let ext = ext.strip_prefix('.').unwrap_or(ext);
    match ext.to_ascii_lowercase().as_str() {
        "html" | "htm" => Some("text/html"),
        "css" => Some("text/css"),
        "js" | "mjs" => Some("text/javascript"),
        "json" => Some("application/json"),
        "xml" => Some("application/xml"),
        "txt" => Some("text/plain"),
        "csv" => Some("text/csv"),
        "md" | "markdown" => Some("text/markdown"),
        "yaml" | "yml" => Some("application/x-yaml"),
        "toml" => Some("application/toml"),
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "svg" => Some("image/svg+xml"),
        "webp" => Some("image/webp"),
        "ico" => Some("image/x-icon"),
        "bmp" => Some("image/bmp"),
        "avif" => Some("image/avif"),
        "mp3" => Some("audio/mpeg"),
        "wav" => Some("audio/wav"),
        "ogg" | "oga" => Some("audio/ogg"),
        "flac" => Some("audio/flac"),
        "aac" => Some("audio/aac"),
        "mp4" | "m4v" => Some("video/mp4"),
        "webm" => Some("video/webm"),
        "avi" => Some("video/x-msvideo"),
        "mov" => Some("video/quicktime"),
        "zip" => Some("application/zip"),
        "gz" | "gzip" => Some("application/gzip"),
        "tar" => Some("application/x-tar"),
        "rar" => Some("application/vnd.rar"),
        "7z" => Some("application/x-7z-compressed"),
        "pdf" => Some("application/pdf"),
        "doc" => Some("application/msword"),
        "docx" => Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
        "xls" => Some("application/vnd.ms-excel"),
        "xlsx" => Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        "ppt" => Some("application/vnd.ms-powerpoint"),
        "pptx" => {
            Some("application/vnd.openxmlformats-officedocument.presentationml.presentation")
        }
        "woff" => Some("font/woff"),
        "woff2" => Some("font/woff2"),
        "ttf" => Some("font/ttf"),
        "otf" => Some("font/otf"),
        "wasm" => Some("application/wasm"),
        "bin" => Some("application/octet-stream"),
        "jsonl" | "ndjson" => Some("application/x-ndjson"),
        "graphql" | "gql" => Some("application/graphql"),
        _ => None,
    }
}

fn lookup_ext(mime: &str) -> Option<&'static str> {
    match mime.to_ascii_lowercase().as_str() {
        "text/html" => Some(".html"),
        "text/css" => Some(".css"),
        "text/javascript" | "application/javascript" => Some(".js"),
        "application/json" => Some(".json"),
        "application/xml" | "text/xml" => Some(".xml"),
        "text/plain" => Some(".txt"),
        "text/csv" => Some(".csv"),
        "text/markdown" => Some(".md"),
        "image/png" => Some(".png"),
        "image/jpeg" => Some(".jpg"),
        "image/gif" => Some(".gif"),
        "image/svg+xml" => Some(".svg"),
        "image/webp" => Some(".webp"),
        "image/x-icon" => Some(".ico"),
        "image/bmp" => Some(".bmp"),
        "image/avif" => Some(".avif"),
        "audio/mpeg" => Some(".mp3"),
        "audio/wav" => Some(".wav"),
        "audio/ogg" => Some(".ogg"),
        "audio/flac" => Some(".flac"),
        "audio/aac" => Some(".aac"),
        "video/mp4" => Some(".mp4"),
        "video/webm" => Some(".webm"),
        "video/x-msvideo" => Some(".avi"),
        "video/quicktime" => Some(".mov"),
        "application/zip" => Some(".zip"),
        "application/gzip" => Some(".gz"),
        "application/x-tar" => Some(".tar"),
        "application/pdf" => Some(".pdf"),
        "application/wasm" => Some(".wasm"),
        "application/octet-stream" => Some(".bin"),
        "font/woff" => Some(".woff"),
        "font/woff2" => Some(".woff2"),
        "font/ttf" => Some(".ttf"),
        "font/otf" => Some(".otf"),
        "application/graphql" => Some(".graphql"),
        _ => None,
    }
}

// =========================================================================
// WebSocket Ping / Pong
// =========================================================================

/// Encode a WebSocket ping frame.
///
/// `data` is an optional payload; defaults to empty.
#[pyfunction]
#[pyo3(signature = (data=None))]
fn ws_encode_ping(py: Python<'_>, data: Option<Vec<u8>>) -> PyObject {
    let data = data.unwrap_or_default();
    let result = py.allow_threads(|| rivex_ws::encode_frame(&rivex_ws::Message::Ping(data)));
    PyBytes::new_bound(py, &result).into()
}

/// Encode a WebSocket pong frame.
///
/// `data` is an optional payload; defaults to empty.
#[pyfunction]
#[pyo3(signature = (data=None))]
fn ws_encode_pong(py: Python<'_>, data: Option<Vec<u8>>) -> PyObject {
    let data = data.unwrap_or_default();
    let result = py.allow_threads(|| rivex_ws::encode_frame(&rivex_ws::Message::Pong(data)));
    PyBytes::new_bound(py, &result).into()
}

// =========================================================================
// GraphQL Parser
// =========================================================================

/// Parse a GraphQL query/mutation/subscription into a JSON AST string.
///
/// Raises `ValueError` on syntax errors.
///
/// Example return (JSON string):
/// ```json
/// {"definitions": [{"kind": "operation", "operation": "query", ...}]}
/// ```
#[pyfunction]
#[pyo3(signature = (query))]
fn parse_graphql(py: Python<'_>, query: String) -> PyResult<String> {
    py.allow_threads(|| {
        let doc = graphql_parser::query::parse_query::<String>(&query)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("{}", e)))?;
        let json_val = build_document_json(&doc);
        Ok(json_val.to_string())
    })
}

/// Validate that a GraphQL query string is syntactically correct.
#[pyfunction]
#[pyo3(signature = (query))]
fn validate_graphql(py: Python<'_>, query: String) -> bool {
    py.allow_threads(|| graphql_parser::query::parse_query::<String>(&query).is_ok())
}

// ── GraphQL AST → JSON helpers ───────────────────────────────────────────

use graphql_parser::query as gql;
use serde_json::json;

fn build_document_json(doc: &gql::Document<'_, String>) -> serde_json::Value {
    let defs: Vec<serde_json::Value> = doc
        .definitions
        .iter()
        .map(|d| match d {
            gql::Definition::Operation(op) => build_operation_json(op),
            gql::Definition::Fragment(frag) => build_fragment_json(frag),
        })
        .collect();
    json!({ "definitions": defs })
}

fn build_operation_json(op: &gql::OperationDefinition<'_, String>) -> serde_json::Value {
    match op {
        gql::OperationDefinition::Query(q) => json!({
            "kind": "operation",
            "operation": "query",
            "name": q.name,
            "variables": build_variables(&q.variable_definitions),
            "selections": build_selections(&q.selection_set),
        }),
        gql::OperationDefinition::Mutation(m) => json!({
            "kind": "operation",
            "operation": "mutation",
            "name": m.name,
            "variables": build_variables(&m.variable_definitions),
            "selections": build_selections(&m.selection_set),
        }),
        gql::OperationDefinition::Subscription(s) => json!({
            "kind": "operation",
            "operation": "subscription",
            "name": s.name,
            "variables": build_variables(&s.variable_definitions),
            "selections": build_selections(&s.selection_set),
        }),
        gql::OperationDefinition::SelectionSet(ss) => json!({
            "kind": "operation",
            "operation": "query",
            "name": null,
            "variables": [],
            "selections": build_selections(ss),
        }),
    }
}

fn build_fragment_json(frag: &gql::FragmentDefinition<'_, String>) -> serde_json::Value {
    let on = match &frag.type_condition {
        gql::TypeCondition::On(name) => name.clone(),
    };
    json!({
        "kind": "fragment",
        "name": frag.name,
        "on": on,
        "selections": build_selections(&frag.selection_set),
    })
}

fn build_variables(vars: &[gql::VariableDefinition<'_, String>]) -> serde_json::Value {
    let v: Vec<serde_json::Value> = vars
        .iter()
        .map(|vd| {
            json!({
                "name": vd.name,
                "type": type_to_string(&vd.var_type),
                "default_value": vd.default_value.as_ref().map(gql_value_to_json),
            })
        })
        .collect();
    serde_json::Value::Array(v)
}

fn build_selections(ss: &gql::SelectionSet<'_, String>) -> serde_json::Value {
    let items: Vec<serde_json::Value> = ss
        .items
        .iter()
        .map(|sel| match sel {
            gql::Selection::Field(f) => {
                let args: Vec<serde_json::Value> = f
                    .arguments
                    .iter()
                    .map(|(name, val)| json!({"name": name, "value": gql_value_to_json(val)}))
                    .collect();
                json!({
                    "kind": "field",
                    "name": f.name,
                    "alias": f.alias,
                    "arguments": args,
                    "selections": build_selections(&f.selection_set),
                })
            }
            gql::Selection::FragmentSpread(fs) => json!({
                "kind": "fragment_spread",
                "name": fs.fragment_name,
            }),
            gql::Selection::InlineFragment(inf) => {
                let on = inf.type_condition.as_ref().map(|tc| match tc {
                    gql::TypeCondition::On(name) => name.clone(),
                });
                json!({
                    "kind": "inline_fragment",
                    "on": on,
                    "selections": build_selections(&inf.selection_set),
                })
            }
        })
        .collect();
    serde_json::Value::Array(items)
}

fn type_to_string(ty: &gql::Type<'_, String>) -> String {
    match ty {
        gql::Type::NamedType(name) => name.clone(),
        gql::Type::ListType(inner) => format!("[{}]", type_to_string(inner)),
        gql::Type::NonNullType(inner) => format!("{}!", type_to_string(inner)),
    }
}

fn gql_value_to_json(val: &gql::Value<'_, String>) -> serde_json::Value {
    match val {
        gql::Value::Variable(name) => json!(format!("${}", name)),
        gql::Value::Int(n) => json!(n.as_i64()),
        gql::Value::Float(f) => json!(f),
        gql::Value::String(s) => json!(s),
        gql::Value::Boolean(b) => json!(b),
        gql::Value::Null => serde_json::Value::Null,
        gql::Value::Enum(e) => json!(e),
        gql::Value::List(items) => {
            serde_json::Value::Array(items.iter().map(gql_value_to_json).collect())
        }
        gql::Value::Object(fields) => {
            let obj: serde_json::Map<String, serde_json::Value> = fields
                .iter()
                .map(|(k, v)| (k.clone(), gql_value_to_json(v)))
                .collect();
            serde_json::Value::Object(obj)
        }
    }
}

// =========================================================================
// Module registration
// =========================================================================

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // HTTP header parsing
    m.add_function(wrap_pyfunction!(parse_raw_headers, m)?)?;
    m.add_function(wrap_pyfunction!(parse_content_type, m)?)?;
    // URL parsing
    m.add_function(wrap_pyfunction!(parse_url, m)?)?;
    m.add_function(wrap_pyfunction!(build_url, m)?)?;
    m.add_function(wrap_pyfunction!(resolve_url, m)?)?;
    // MIME sniffing
    m.add_function(wrap_pyfunction!(sniff_mime_type, m)?)?;
    m.add_function(wrap_pyfunction!(mime_from_extension, m)?)?;
    m.add_function(wrap_pyfunction!(extension_from_mime, m)?)?;
    // WebSocket ping/pong
    m.add_function(wrap_pyfunction!(ws_encode_ping, m)?)?;
    m.add_function(wrap_pyfunction!(ws_encode_pong, m)?)?;
    // GraphQL
    m.add_function(wrap_pyfunction!(parse_graphql, m)?)?;
    m.add_function(wrap_pyfunction!(validate_graphql, m)?)?;
    Ok(())
}
