use pyo3::prelude::*;
use pyo3::types::PyDict;

// ── Multipart form parser ────────────────────────────────────────
// Parse raw multipart body given boundary. Returns JSON with parts.

#[pyfunction]
#[pyo3(signature = (body, boundary))]
fn parse_multipart_raw(py: Python<'_>, body: Vec<u8>, boundary: String) -> PyResult<String> {
    py.allow_threads(|| {
        let delimiter = format!("--{}", boundary);
        let body_str = String::from_utf8_lossy(&body);
        let parts: Vec<&str> = body_str.split(&delimiter).collect();

        let mut result = Vec::new();
        for part in parts.iter().skip(1) {
            let part = part.trim_start_matches("\r\n");
            if part.starts_with("--") {
                break;
            } // end boundary

            // Split headers from body
            if let Some(idx) = part.find("\r\n\r\n") {
                let headers_section = &part[..idx];
                let body_section = part[idx + 4..].trim_end_matches("\r\n");

                let mut name = None;
                let mut filename = None;
                let mut content_type = None;

                for line in headers_section.lines() {
                    let lower = line.to_lowercase();
                    if lower.starts_with("content-disposition:") {
                        // Parse name="..." and filename="..."
                        if let Some(n) = extract_param(line, "name") {
                            name = Some(n);
                        }
                        if let Some(f) = extract_param(line, "filename") {
                            filename = Some(f);
                        }
                    } else if lower.starts_with("content-type:") {
                        content_type =
                            Some(line.split(':').nth(1).unwrap_or("").trim().to_string());
                    }
                }

                result.push(serde_json::json!({
                    "name": name,
                    "filename": filename,
                    "content_type": content_type,
                    "data": body_section,
                }));
            }
        }

        Ok(serde_json::to_string(&result).unwrap_or_default())
    })
}

fn extract_param(header: &str, param: &str) -> Option<String> {
    let search = format!("{}=\"", param);
    if let Some(start) = header.find(&search) {
        let rest = &header[start + search.len()..];
        if let Some(end) = rest.find('"') {
            return Some(rest[..end].to_string());
        }
    }
    None
}

// ── URL query string parser ──────────────────────────────────────

#[pyfunction]
#[pyo3(signature = (query))]
fn parse_query_string_ext(py: Python<'_>, query: String) -> PyResult<PyObject> {
    let dict = PyDict::new_bound(py);
    let qs = query.strip_prefix('?').unwrap_or(&query);
    for pair in qs.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        let key = percent_encoding::percent_decode_str(key)
            .decode_utf8_lossy()
            .to_string();
        let value = percent_encoding::percent_decode_str(value)
            .decode_utf8_lossy()
            .to_string();
        dict.set_item(key, value)?;
    }
    Ok(dict.into())
}

#[pyfunction]
#[pyo3(signature = (params))]
fn build_query_string(_py: Python<'_>, params: &Bound<'_, PyDict>) -> PyResult<String> {
    let mut parts = Vec::new();
    for (key, val) in params.iter() {
        let k: String = key.extract()?;
        let v: String = val.str()?.to_string();
        let k_enc = percent_encoding::utf8_percent_encode(
            &k,
            percent_encoding::NON_ALPHANUMERIC,
        )
        .to_string();
        let v_enc = percent_encoding::utf8_percent_encode(
            &v,
            percent_encoding::NON_ALPHANUMERIC,
        )
        .to_string();
        parts.push(format!("{}={}", k_enc, v_enc));
    }
    Ok(parts.join("&"))
}

// ── JWT encode/decode (algorithm-selectable; canonical jwt_* lives in lib.rs) ──
// Using jsonwebtoken crate for full JWT support

#[pyfunction]
#[pyo3(signature = (payload_json, secret, algorithm="HS256"))]
fn jwt_encode_alg(
    py: Python<'_>,
    payload_json: String,
    secret: String,
    algorithm: &str,
) -> PyResult<String> {
    py.allow_threads(|| {
        let claims: serde_json::Value = serde_json::from_str(&payload_json)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;

        let alg = match algorithm {
            "HS256" => jsonwebtoken::Algorithm::HS256,
            "HS384" => jsonwebtoken::Algorithm::HS384,
            "HS512" => jsonwebtoken::Algorithm::HS512,
            _ => {
                return Err(pyo3::exceptions::PyValueError::new_err(format!(
                    "unsupported algorithm: {}",
                    algorithm
                )))
            }
        };

        let header = jsonwebtoken::Header::new(alg);
        let key = jsonwebtoken::EncodingKey::from_secret(secret.as_bytes());

        jsonwebtoken::encode(&header, &claims, &key)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    })
}

#[pyfunction]
#[pyo3(signature = (token, secret, algorithm="HS256", validate=true))]
fn jwt_decode_alg(
    py: Python<'_>,
    token: String,
    secret: String,
    algorithm: &str,
    validate: bool,
) -> PyResult<String> {
    py.allow_threads(|| {
        let alg = match algorithm {
            "HS256" => jsonwebtoken::Algorithm::HS256,
            "HS384" => jsonwebtoken::Algorithm::HS384,
            "HS512" => jsonwebtoken::Algorithm::HS512,
            _ => {
                return Err(pyo3::exceptions::PyValueError::new_err(format!(
                    "unsupported algorithm: {}",
                    algorithm
                )))
            }
        };

        let key = jsonwebtoken::DecodingKey::from_secret(secret.as_bytes());
        let mut validation = jsonwebtoken::Validation::new(alg);
        if !validate {
            validation.insecure_disable_signature_validation();
            validation.validate_exp = false;
            validation.validate_aud = false;
        }
        validation.required_spec_claims = std::collections::HashSet::new();

        let data = jsonwebtoken::decode::<serde_json::Value>(&token, &key, &validation)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;

        serde_json::to_string(&data.claims)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
    })
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    // Query string helpers (unique names — do not shadow lib.rs parse_query_string)
    m.add_function(wrap_pyfunction!(parse_query_string_ext, m)?)?;
    m.add_function(wrap_pyfunction!(build_query_string, m)?)?;
    // Raw boundary-based multipart → JSON (lib.rs parse_multipart is canonical)
    m.add_function(wrap_pyfunction!(parse_multipart_raw, m)?)?;
    // Algorithm-selectable JWT (lib.rs jwt_encode/jwt_decode are canonical)
    m.add_function(wrap_pyfunction!(jwt_encode_alg, m)?)?;
    m.add_function(wrap_pyfunction!(jwt_decode_alg, m)?)?;
    Ok(())
}
