mod const_router;
mod tree;

pub use const_router::{encode_response, CachedResponse, ConstInsertError, ConstRouter};
pub use tree::{InsertError, Router};

use regex::Regex;
use std::collections::HashMap;

pub struct Match<'a, T> {
    pub handler: &'a T,
    pub params: Params,
}

#[derive(Debug, Clone, Default)]
pub struct Params {
    inner: HashMap<String, String>,
}

impl Params {
    pub fn new() -> Self {
        Self {
            inner: HashMap::new(),
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.inner.get(key).map(|s| s.as_str())
    }

    pub fn into_map(self) -> HashMap<String, String> {
        self.inner
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn insert(&mut self, key: String, value: String) {
        self.inner.insert(key, value);
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.inner.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }
}

impl From<HashMap<String, String>> for Params {
    fn from(inner: HashMap<String, String>) -> Self {
        Self { inner }
    }
}

pub fn convert_path_pattern(path: &str) -> String {
    let mut result = String::new();
    let bytes = path.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'{' {
            let start = i + 1;
            let mut depth = 1;
            let mut end = start;
            while end < bytes.len() && depth > 0 {
                if bytes[end] == b'{' {
                    depth += 1;
                } else if bytes[end] == b'}' {
                    depth -= 1;
                }
                if depth > 0 {
                    end += 1;
                }
            }
            if depth == 0 {
                let inner = &path[start..end];
                if let Some(colon) = inner.find(':') {
                    let name = &inner[..colon];
                    let hint = &inner[colon + 1..];
                    if hint == "path" {
                        result.push('*');
                        result.push_str(name);
                    } else {
                        result.push(':');
                        result.push_str(name);
                    }
                } else {
                    result.push(':');
                    result.push_str(inner);
                }
                i = end + 1;
            } else {
                result.push('{');
                i += 1;
            }
        } else {
            result.push(bytes[i] as char);
            i += 1;
        }
    }

    result
}

// ---------------------------------------------------------------------------
// Type constraints — extracted from path patterns like {id:int}, {slug:re:...}
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum TypeConstraint {
    Int,
    Float,
    Uuid,
    Str,
    Path,
    Re(String),
}

pub fn extract_type_constraints(path: &str) -> HashMap<String, TypeConstraint> {
    let mut constraints = HashMap::new();
    let bytes = path.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'{' {
            let start = i + 1;
            let mut depth = 1;
            let mut j = start;
            while j < bytes.len() && depth > 0 {
                if bytes[j] == b'{' {
                    depth += 1;
                } else if bytes[j] == b'}' {
                    depth -= 1;
                }
                j += 1;
            }
            let inner = &path[start..j - 1];
            if let Some(colon) = inner.find(':') {
                let name = &inner[..colon];
                let hint = &inner[colon + 1..];
                let tc = if let Some(re) = hint.strip_prefix("re:") {
                    TypeConstraint::Re(re.to_string())
                } else {
                    match hint {
                        "int" => TypeConstraint::Int,
                        "float" => TypeConstraint::Float,
                        "uuid" => TypeConstraint::Uuid,
                        "path" => TypeConstraint::Path,
                        _ => TypeConstraint::Str,
                    }
                };
                constraints.insert(name.to_string(), tc);
            }
            i = j;
        } else {
            i += 1;
        }
    }

    constraints
}

static UUID_RE: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| {
    Regex::new(r"^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$")
        .unwrap()
});

pub fn validate_path_params(
    params: &HashMap<String, String>,
    constraints: &HashMap<String, TypeConstraint>,
) -> bool {
    for (name, tc) in constraints {
        let val = match params.get(name) {
            Some(v) => v,
            None => continue,
        };
        match tc {
            TypeConstraint::Int => {
                if !val.bytes().all(|b| b.is_ascii_digit()) || val.is_empty() {
                    return false;
                }
            }
            TypeConstraint::Float => {
                if val.is_empty() || !val.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
                    return false;
                }
            }
            TypeConstraint::Uuid => {
                if !UUID_RE.is_match(val) {
                    return false;
                }
            }
            TypeConstraint::Re(pattern) => {
                if let Ok(re) = Regex::new(&format!("^{}$", pattern)) {
                    if !re.is_match(val) {
                        return false;
                    }
                }
            }
            TypeConstraint::Str | TypeConstraint::Path => {}
        }
    }
    true
}

// ---------------------------------------------------------------------------
// Regex-based path matching (for host routes, websocket, fallback)
// ---------------------------------------------------------------------------

struct TypePattern {
    regex: &'static str,
    converter: Option<fn(&str) -> Option<MatchValue>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MatchValue {
    Str(String),
    Int(i64),
    Float(f64),
}

impl MatchValue {
    pub fn as_str(&self) -> String {
        match self {
            MatchValue::Str(s) => s.clone(),
            MatchValue::Int(i) => i.to_string(),
            MatchValue::Float(f) => f.to_string(),
        }
    }
}

fn type_patterns() -> HashMap<&'static str, TypePattern> {
    let mut m = HashMap::new();
    m.insert(
        "int",
        TypePattern {
            regex: r"([0-9]+)",
            converter: Some(|s: &str| s.parse::<i64>().ok().map(MatchValue::Int)),
        },
    );
    m.insert(
        "float",
        TypePattern {
            regex: r"([0-9.]+)",
            converter: Some(|s: &str| s.parse::<f64>().ok().map(MatchValue::Float)),
        },
    );
    m.insert(
        "uuid",
        TypePattern {
            regex: r"([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})",
            converter: None,
        },
    );
    m.insert(
        "path",
        TypePattern {
            regex: r"(.+)",
            converter: None,
        },
    );
    m.insert(
        "str",
        TypePattern {
            regex: r"([^/]+)",
            converter: None,
        },
    );
    m
}

type MatchConverter = fn(&str) -> Option<MatchValue>;

pub fn match_path(pattern: &str, path: &str) -> Option<HashMap<String, MatchValue>> {
    let patterns = type_patterns();
    let mut names: Vec<String> = Vec::new();
    let mut converters: Vec<Option<MatchConverter>> = Vec::new();
    let mut parts: Vec<String> = Vec::new();

    if pattern == "/" {
        return if path == "/" {
            Some(HashMap::new())
        } else {
            None
        };
    }

    for segment in pattern.trim_matches('/').split('/') {
        if segment.starts_with('{') && segment.ends_with('}') {
            let inner = &segment[1..segment.len() - 1];
            if let Some(colon) = inner.find(':') {
                let name = &inner[..colon];
                let type_name = &inner[colon + 1..];
                if let Some(re_pattern) = type_name.strip_prefix("re:") {
                    names.push(name.to_string());
                    converters.push(None);
                    parts.push(format!("({})", re_pattern));
                } else if let Some(tp) = patterns.get(type_name) {
                    names.push(name.to_string());
                    converters.push(tp.converter);
                    parts.push(tp.regex.to_string());
                } else {
                    names.push(name.to_string());
                    converters.push(None);
                    parts.push("([^/]+)".to_string());
                }
            } else {
                names.push(inner.to_string());
                converters.push(None);
                parts.push("([^/]+)".to_string());
            }
        } else {
            parts.push(regex::escape(segment));
        }
    }

    let regex_str = format!("^/{regex}$", regex = parts.join("/"));
    let re = Regex::new(&regex_str).ok()?;
    let caps = re.captures(path)?;

    let mut result = HashMap::new();
    for (i, (name, converter)) in names.iter().zip(converters.iter()).enumerate() {
        let raw = caps.get(i + 1)?.as_str();
        let value = if let Some(conv) = converter {
            conv(raw)?
        } else {
            MatchValue::Str(raw.to_string())
        };
        result.insert(name.clone(), value);
    }

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_params_new() {
        let params = Params::new();
        assert!(params.get("anything").is_none());
    }

    #[test]
    fn test_params_insert_and_get() {
        let mut params = Params::new();
        params.insert("id".to_string(), "42".to_string());
        assert_eq!(params.get("id"), Some("42"));
    }

    #[test]
    fn test_params_into_map() {
        let mut params = Params::new();
        params.insert("a".to_string(), "1".to_string());
        params.insert("b".to_string(), "2".to_string());
        let map = params.into_map();
        assert_eq!(map.len(), 2);
        assert_eq!(map.get("a").unwrap(), "1");
        assert_eq!(map.get("b").unwrap(), "2");
    }

    #[test]
    fn test_params_iter() {
        let mut params = Params::new();
        params.insert("x".to_string(), "10".to_string());
        params.insert("y".to_string(), "20".to_string());
        let collected: HashMap<&str, &str> = params.iter().collect();
        assert_eq!(collected.len(), 2);
        assert_eq!(collected["x"], "10");
        assert_eq!(collected["y"], "20");
    }

    #[test]
    fn test_params_from_hashmap() {
        let mut map = HashMap::new();
        map.insert("key".to_string(), "value".to_string());
        let params = Params::from(map);
        assert_eq!(params.get("key"), Some("value"));
    }

    #[test]
    fn test_params_default() {
        let params = Params::default();
        assert!(params.get("anything").is_none());
        assert_eq!(params.into_map().len(), 0);
    }

    #[test]
    fn test_convert_path_no_params() {
        assert_eq!(convert_path_pattern("/hello"), "/hello");
    }

    #[test]
    fn test_convert_path_single_param() {
        assert_eq!(convert_path_pattern("/users/{id}"), "/users/:id");
    }

    #[test]
    fn test_convert_path_multiple_params() {
        assert_eq!(
            convert_path_pattern("/users/{user_id}/posts/{post_id}"),
            "/users/:user_id/posts/:post_id"
        );
    }

    #[test]
    fn test_convert_path_typed_int() {
        assert_eq!(convert_path_pattern("/items/{id:int}"), "/items/:id");
    }

    #[test]
    fn test_convert_path_typed_uuid() {
        assert_eq!(convert_path_pattern("/items/{id:uuid}"), "/items/:id");
    }

    #[test]
    fn test_convert_path_catchall() {
        assert_eq!(
            convert_path_pattern("/files/{filepath:path}"),
            "/files/*filepath"
        );
    }

    #[test]
    fn test_convert_path_regex() {
        assert_eq!(
            convert_path_pattern("/articles/{slug:re:[a-z]+}"),
            "/articles/:slug"
        );
    }

    #[test]
    fn test_convert_path_empty() {
        assert_eq!(convert_path_pattern(""), "");
    }

    // --- extract_type_constraints tests ---

    #[test]
    fn test_extract_no_constraints() {
        let c = extract_type_constraints("/users/{id}");
        assert!(c.is_empty());
    }

    #[test]
    fn test_extract_int_constraint() {
        let c = extract_type_constraints("/items/{id:int}");
        assert_eq!(c.get("id"), Some(&TypeConstraint::Int));
    }

    #[test]
    fn test_extract_multiple_constraints() {
        let c = extract_type_constraints("/items/{id:int}/reviews/{rid:uuid}");
        assert_eq!(c.get("id"), Some(&TypeConstraint::Int));
        assert_eq!(c.get("rid"), Some(&TypeConstraint::Uuid));
    }

    #[test]
    fn test_extract_regex_constraint() {
        let c = extract_type_constraints("/codes/{code:re:[A-Z]{3}}");
        assert_eq!(
            c.get("code"),
            Some(&TypeConstraint::Re("[A-Z]{3}".to_string()))
        );
    }

    // --- validate_path_params tests ---

    #[test]
    fn test_validate_int_valid() {
        let mut params = HashMap::new();
        params.insert("id".to_string(), "42".to_string());
        let mut constraints = HashMap::new();
        constraints.insert("id".to_string(), TypeConstraint::Int);
        assert!(validate_path_params(&params, &constraints));
    }

    #[test]
    fn test_validate_int_invalid() {
        let mut params = HashMap::new();
        params.insert("id".to_string(), "abc".to_string());
        let mut constraints = HashMap::new();
        constraints.insert("id".to_string(), TypeConstraint::Int);
        assert!(!validate_path_params(&params, &constraints));
    }

    #[test]
    fn test_validate_uuid_valid() {
        let mut params = HashMap::new();
        params.insert(
            "id".to_string(),
            "550e8400-e29b-41d4-a716-446655440000".to_string(),
        );
        let mut constraints = HashMap::new();
        constraints.insert("id".to_string(), TypeConstraint::Uuid);
        assert!(validate_path_params(&params, &constraints));
    }

    #[test]
    fn test_validate_uuid_invalid() {
        let mut params = HashMap::new();
        params.insert("id".to_string(), "not-a-uuid".to_string());
        let mut constraints = HashMap::new();
        constraints.insert("id".to_string(), TypeConstraint::Uuid);
        assert!(!validate_path_params(&params, &constraints));
    }

    #[test]
    fn test_validate_regex_valid() {
        let mut params = HashMap::new();
        params.insert("code".to_string(), "ABC".to_string());
        let mut constraints = HashMap::new();
        constraints.insert(
            "code".to_string(),
            TypeConstraint::Re("[A-Z]{3}".to_string()),
        );
        assert!(validate_path_params(&params, &constraints));
    }

    #[test]
    fn test_validate_regex_invalid() {
        let mut params = HashMap::new();
        params.insert("code".to_string(), "abc".to_string());
        let mut constraints = HashMap::new();
        constraints.insert(
            "code".to_string(),
            TypeConstraint::Re("[A-Z]{3}".to_string()),
        );
        assert!(!validate_path_params(&params, &constraints));
    }

    // --- match_path tests ---

    #[test]
    fn test_match_path_simple() {
        let m = match_path("/users/{id}", "/users/42").unwrap();
        assert_eq!(m.get("id"), Some(&MatchValue::Str("42".to_string())));
    }

    #[test]
    fn test_match_path_int() {
        let m = match_path("/items/{id:int}", "/items/7").unwrap();
        assert_eq!(m.get("id"), Some(&MatchValue::Int(7)));
    }

    #[test]
    fn test_match_path_no_match() {
        assert!(match_path("/users/{id}", "/posts/42").is_none());
    }

    #[test]
    fn test_match_path_root() {
        let m = match_path("/", "/").unwrap();
        assert!(m.is_empty());
    }

    #[test]
    fn test_match_path_root_no_match() {
        assert!(match_path("/", "/other").is_none());
    }

    #[test]
    fn test_match_path_uuid() {
        let m = match_path(
            "/items/{id:uuid}",
            "/items/550e8400-e29b-41d4-a716-446655440000",
        )
        .unwrap();
        assert_eq!(
            m.get("id"),
            Some(&MatchValue::Str(
                "550e8400-e29b-41d4-a716-446655440000".to_string()
            ))
        );
    }

    #[test]
    fn test_match_path_regex() {
        let m = match_path("/codes/{code:re:[A-Z]{3}}", "/codes/ABC").unwrap();
        assert_eq!(m.get("code"), Some(&MatchValue::Str("ABC".to_string())));
    }

    #[test]
    fn test_match_path_regex_no_match() {
        assert!(match_path("/codes/{code:re:[A-Z]{3}}", "/codes/abc").is_none());
    }

    #[test]
    fn test_match_path_catchall() {
        let m = match_path("/files/{fp:path}", "/files/a/b/c.txt").unwrap();
        assert_eq!(m.get("fp"), Some(&MatchValue::Str("a/b/c.txt".to_string())));
    }

    #[test]
    fn test_match_path_float() {
        let m = match_path("/values/{v:float}", "/values/2.5").unwrap();
        assert_eq!(m.get("v"), Some(&MatchValue::Float(2.5)));
    }
}
