//! Query-string parsing utility.

use std::collections::HashMap;

use crate::abstraction::UtilityTrait;

/// Query-string parsing utility.
pub struct QueryString;

impl QueryString {
    /// Parse a `application/x-www-form-urlencoded` query or body
    /// string into a multi-map of `name -> values[]`.
    pub fn parse(qs: &str) -> HashMap<String, Vec<String>> {
        let mut out: HashMap<String, Vec<String>> = HashMap::new();
        if qs.is_empty() {
            return out;
        }
        for pair in qs.split('&') {
            if pair.is_empty() {
                continue;
            }
            let (key, value) = match pair.find('=') {
                Some(pos) => (&pair[..pos], &pair[pos + 1..]),
                None => (pair, ""),
            };
            let key = percent_encoding::percent_decode_str(key)
                .decode_utf8_lossy()
                .into_owned();
            let value = percent_encoding::percent_decode_str(value)
                .decode_utf8_lossy()
                .into_owned();
            out.entry(key).or_default().push(value);
        }
        out
    }
}

impl UtilityTrait for QueryString {
    fn utility_kind(&self) -> &'static str {
        "query_string"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn simple() {
        let qs = QueryString::parse("a=1&b=2");
        assert_eq!(qs["a"], vec!["1"]);
        assert_eq!(qs["b"], vec!["2"]);
    }
    #[test]
    fn multi() {
        let qs = QueryString::parse("a=1&a=2&a=3");
        assert_eq!(qs["a"], vec!["1", "2", "3"]);
    }
    #[test]
    fn encoded() {
        let qs = QueryString::parse("name=hello%20world&key=a%26b");
        assert_eq!(qs["name"], vec!["hello world"]);
        assert_eq!(qs["key"], vec!["a&b"]);
    }
    #[test]
    fn empty() {
        assert!(QueryString::parse("").is_empty());
    }
    #[test]
    fn no_value() {
        let qs = QueryString::parse("flag");
        assert_eq!(qs["flag"], vec![""]);
    }
    #[test]
    fn utility_kind() {
        assert_eq!(QueryString.utility_kind(), "query_string");
    }
}
