use serde_json::{json, Value};

pub fn string_schema() -> Value {
    json!({"type": "string"})
}

pub fn integer_schema() -> Value {
    json!({"type": "integer"})
}

pub fn number_schema() -> Value {
    json!({"type": "number"})
}

pub fn boolean_schema() -> Value {
    json!({"type": "boolean"})
}

pub fn array_schema(items: Value) -> Value {
    json!({"type": "array", "items": items})
}

pub fn object_schema(properties: Vec<(&str, Value)>, required: Vec<&str>) -> Value {
    let mut props = serde_json::Map::new();
    for (name, schema) in properties {
        props.insert(name.to_string(), schema);
    }
    let mut obj = json!({"type": "object", "properties": props});
    if !required.is_empty() {
        obj["required"] = json!(required);
    }
    obj
}

pub fn ref_schema(ref_path: &str) -> Value {
    json!({"$ref": ref_path})
}

pub fn schema_for_rust_type(type_name: &str) -> Value {
    match type_name {
        "String" | "&str" | "str" => string_schema(),
        "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" | "isize" | "usize" => {
            integer_schema()
        }
        "f32" | "f64" => number_schema(),
        "bool" => boolean_schema(),
        _ => json!({"type": "object"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_string_schema() {
        assert_eq!(string_schema(), json!({"type": "string"}));
    }

    #[test]
    fn test_integer_schema() {
        assert_eq!(integer_schema(), json!({"type": "integer"}));
    }

    #[test]
    fn test_number_schema() {
        assert_eq!(number_schema(), json!({"type": "number"}));
    }

    #[test]
    fn test_boolean_schema() {
        assert_eq!(boolean_schema(), json!({"type": "boolean"}));
    }

    #[test]
    fn test_array_schema() {
        let result = array_schema(string_schema());
        assert_eq!(
            result,
            json!({"type": "array", "items": {"type": "string"}})
        );
    }

    #[test]
    fn test_object_schema_basic() {
        let result = object_schema(
            vec![("name", string_schema()), ("age", integer_schema())],
            vec!["name"],
        );
        assert_eq!(result["type"], "object");
        assert_eq!(result["properties"]["name"], json!({"type": "string"}));
        assert_eq!(result["properties"]["age"], json!({"type": "integer"}));
        assert_eq!(result["required"], json!(["name"]));
    }

    #[test]
    fn test_object_schema_no_required() {
        let result = object_schema(vec![("name", string_schema())], vec![]);
        assert_eq!(result["type"], "object");
        assert!(result.get("required").is_none());
    }

    #[test]
    fn test_ref_schema() {
        assert_eq!(
            ref_schema("#/components/schemas/User"),
            json!({"$ref": "#/components/schemas/User"})
        );
    }

    #[test]
    fn test_schema_for_string() {
        assert_eq!(schema_for_rust_type("String"), json!({"type": "string"}));
    }

    #[test]
    fn test_schema_for_str() {
        assert_eq!(schema_for_rust_type("&str"), json!({"type": "string"}));
    }

    #[test]
    fn test_schema_for_integers() {
        for ty in &[
            "i8", "i16", "i32", "i64", "u8", "u16", "u32", "u64", "isize", "usize",
        ] {
            assert_eq!(
                schema_for_rust_type(ty),
                json!({"type": "integer"}),
                "Failed for type: {}",
                ty
            );
        }
    }

    #[test]
    fn test_schema_for_floats() {
        assert_eq!(schema_for_rust_type("f32"), json!({"type": "number"}));
        assert_eq!(schema_for_rust_type("f64"), json!({"type": "number"}));
    }

    #[test]
    fn test_schema_for_bool() {
        assert_eq!(schema_for_rust_type("bool"), json!({"type": "boolean"}));
    }

    #[test]
    fn test_schema_for_unknown() {
        assert_eq!(schema_for_rust_type("MyStruct"), json!({"type": "object"}));
    }
}
