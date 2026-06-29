pub fn parse_accept(header: &str) -> Vec<(String, f32)> {
    let mut types = Vec::new();
    for item in header.split(',') {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        let mut parts = item.split(';');
        let media = parts.next().unwrap_or("").trim().to_string();
        let mut q: f32 = 1.0;
        for param in parts {
            let param = param.trim();
            if let Some(val) = param.strip_prefix("q=") {
                q = val.parse().unwrap_or(1.0);
            }
        }
        types.push((media, q));
    }
    types.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    types
}

pub fn best_match(accept_header: &str, available: &[&str]) -> Option<String> {
    if available.is_empty() {
        return None;
    }
    if accept_header.is_empty() {
        return Some(available[0].to_string());
    }
    let parsed = parse_accept(accept_header);
    for (media, _) in &parsed {
        if available.contains(&media.as_str()) {
            return Some(media.clone());
        }
        if media == "*/*" {
            return Some(available[0].to_string());
        }
        if media.ends_with("/*") {
            let main = media.split('/').next().unwrap_or("");
            let prefix = format!("{}/", main);
            for avail in available {
                if avail.starts_with(&prefix) {
                    return Some(avail.to_string());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_accept_simple() {
        let result = parse_accept("text/html, application/json");
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].0, "text/html");
        assert_eq!(result[1].0, "application/json");
    }

    #[test]
    fn test_parse_accept_with_quality() {
        let result = parse_accept("text/html;q=0.9, application/json;q=1.0");
        assert_eq!(result[0].0, "application/json");
        assert_eq!(result[1].0, "text/html");
    }

    #[test]
    fn test_best_match_exact() {
        let r = best_match(
            "application/json, text/html",
            &["text/html", "application/json"],
        );
        assert_eq!(r, Some("application/json".to_string()));
    }

    #[test]
    fn test_best_match_wildcard() {
        let r = best_match("*/*", &["application/json"]);
        assert_eq!(r, Some("application/json".to_string()));
    }

    #[test]
    fn test_best_match_type_wildcard() {
        let r = best_match("text/*", &["application/json", "text/plain"]);
        assert_eq!(r, Some("text/plain".to_string()));
    }

    #[test]
    fn test_best_match_empty_header() {
        let r = best_match("", &["application/json"]);
        assert_eq!(r, Some("application/json".to_string()));
    }

    #[test]
    fn test_best_match_no_match() {
        let r = best_match("image/png", &["application/json", "text/html"]);
        assert_eq!(r, None);
    }

    #[test]
    fn test_best_match_empty_available() {
        let r = best_match("text/html", &[]);
        assert_eq!(r, None);
    }
}
