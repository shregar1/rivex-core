//! Jsonable encoder — convert a `serde_json::Value` into a
//! JSON-serialisable form with include / exclude /
//! exclude_none filtering.

use std::collections::HashSet;

use serde_json::Value;

use crate::abstraction::UtilityTrait;

/// Jsonable encoder — strip / include / exclude fields from a
/// `serde_json::Value` before serialisation.
pub struct Jsonable;

impl Jsonable {
    /// Recursively convert `value` into a JSON-serialisable
    /// form. `include`/`exclude` filter by object key;
    /// `exclude_none` drops `null` fields. Dates, datetimes,
    /// UUIDs, decimals are expected as strings in the input.
    /// bytes -> string (utf-8 lossy).
    pub fn encode(
        value: &Value,
        include: Option<&HashSet<String>>,
        exclude: Option<&HashSet<String>>,
        exclude_none: bool,
    ) -> Value {
        match value {
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => value.clone(),
            Value::Array(arr) => {
                let items: Vec<Value> = arr
                    .iter()
                    .map(|v| Self::encode(v, include, exclude, exclude_none))
                    .collect();
                Value::Array(items)
            }
            Value::Object(obj) => {
                let mut out = serde_json::Map::new();
                for (k, v) in obj {
                    if let Some(inc) = include {
                        if !inc.contains(k) {
                            continue;
                        }
                    }
                    if let Some(exc) = exclude {
                        if exc.contains(k) {
                            continue;
                        }
                    }
                    if exclude_none && v.is_null() {
                        continue;
                    }
                    out.insert(k.clone(), Self::encode(v, include, exclude, exclude_none));
                }
                Value::Object(out)
            }
        }
    }
}

impl UtilityTrait for Jsonable {
    fn utility_kind(&self) -> &'static str {
        "jsonable"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn primitives() {
        assert_eq!(Jsonable::encode(&Value::Null, None, None, false), Value::Null);
        assert_eq!(Jsonable::encode(&Value::Bool(true), None, None, false), Value::Bool(true));
    }
    #[test]
    fn array() {
        let arr = serde_json::json!([1, "two", null]);
        assert_eq!(Jsonable::encode(&arr, None, None, false), arr);
    }
    #[test]
    fn exclude_none() {
        let obj = serde_json::json!({"a": 1, "b": null, "c": "hello"});
        let r = Jsonable::encode(&obj, None, None, true);
        assert!(r.as_object().unwrap().get("b").is_none());
        assert_eq!(r["a"], 1);
    }
    #[test]
    fn include() {
        let obj = serde_json::json!({"a": 1, "b": 2, "c": 3});
        let inc: HashSet<String> = ["a".into(), "c".into()].into();
        let r = Jsonable::encode(&obj, Some(&inc), None, false);
        let mut keys: Vec<&str> = r.as_object().unwrap().keys().map(|s| s.as_str()).collect();
        keys.sort();
        assert_eq!(keys, vec!["a", "c"]);
    }
    #[test]
    fn exclude() {
        let obj = serde_json::json!({"a": 1, "b": 2});
        let exc: HashSet<String> = ["b".into()].into();
        let r = Jsonable::encode(&obj, None, Some(&exc), false);
        assert!(r.as_object().unwrap().get("b").is_none());
        assert_eq!(r["a"], 1);
    }
    #[test]
    fn utility_kind() {
        assert_eq!(Jsonable.utility_kind(), "jsonable");
    }
}
