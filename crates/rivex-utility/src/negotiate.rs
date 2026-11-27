//! HTTP content negotiation utilities (parse `Accept` header,
//! pick the best MIME from a supported list).

use crate::abstraction::UtilityTrait;

/// Content negotiation utility.
pub struct Negotiate;

impl Negotiate {
    /// Parse an `Accept` header into a list of `(mime, q)`
    /// pairs sorted by quality descending.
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

    /// Pick the best MIME from `accept_header` for the
    /// server-supplied `available` list. Supports the
    /// `*/*` wildcard, type-prefix wildcards (`text/*`),
    /// and `q=` quality values.
    pub fn best_match(accept_header: &str, available: &[&str]) -> Option<String> {
        if available.is_empty() {
            return None;
        }
        if accept_header.is_empty() {
            return Some(available[0].to_string());
        }
        let parsed = Self::parse_accept(accept_header);
        for (media, _) in &parsed {
            if available.contains(&media.as_str()) {
                return Some(media.clone());
            }
            if media == "*/*" {
                return Some(available[0].to_string());
            }
            if media.ends_with("/*") {
                let main = media.split('/').next().unwrap_or("");
                let prefix = format!("{main}/");
                for avail in available {
                    if avail.starts_with(&prefix) {
                        return Some(avail.to_string());
                    }
                }
            }
        }
        None
    }
}

impl UtilityTrait for Negotiate {
    fn utility_kind(&self) -> &'static str {
        "negotiate"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_accept_simple() {
        let r = Negotiate::parse_accept("text/html, application/json");
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].0, "text/html");
        assert_eq!(r[1].0, "application/json");
    }
    #[test]
    fn parse_accept_with_quality() {
        let r = Negotiate::parse_accept("text/html;q=0.9, application/json;q=1.0");
        assert_eq!(r[0].0, "application/json");
        assert_eq!(r[1].0, "text/html");
    }
    #[test]
    fn best_match_exact() {
        let r = Negotiate::best_match(
            "application/json, text/html",
            &["text/html", "application/json"],
        );
        assert_eq!(r, Some("application/json".into()));
    }
    #[test]
    fn best_match_wildcard() {
        let r = Negotiate::best_match("*/*", &["application/json"]);
        assert_eq!(r, Some("application/json".into()));
    }
    #[test]
    fn best_match_type_wildcard() {
        let r = Negotiate::best_match("text/*", &["application/json", "text/plain"]);
        assert_eq!(r, Some("text/plain".into()));
    }
    #[test]
    fn best_match_empty_header() {
        let r = Negotiate::best_match("", &["application/json"]);
        assert_eq!(r, Some("application/json".into()));
    }
    #[test]
    fn best_match_no_match() {
        let r = Negotiate::best_match("image/png", &["application/json", "text/html"]);
        assert_eq!(r, None);
    }
    #[test]
    fn best_match_empty_available() {
        let r = Negotiate::best_match("text/html", &[]);
        assert_eq!(r, None);
    }
    #[test]
    fn utility_kind() {
        assert_eq!(Negotiate.utility_kind(), "negotiate");
    }
}
