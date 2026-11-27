//! Type-coercion utility.

use std::fmt;

use crate::abstraction::UtilityTrait;

/// A value coerced to a target type.
#[derive(Debug, Clone, PartialEq)]
pub enum CoercedValue {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
}

impl fmt::Display for CoercedValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Int(v) => write!(f, "{v}"),
            Self::Float(v) => write!(f, "{v}"),
            Self::Bool(v) => write!(f, "{v}"),
            Self::Str(v) => f.write_str(v),
        }
    }
}

/// Type coercion utility.
pub struct Coerce;

impl Coerce {
    /// Coerce a string to the given target type
    /// (`"int"`, `"float"`, `"bool"`, `"str"`).
    pub fn to(value: &str, target_type: &str) -> Result<CoercedValue, String> {
        match target_type {
            "int" => value
                .parse::<i64>()
                .map(CoercedValue::Int)
                .map_err(|_| format!("Cannot convert '{value}' to int")),
            "float" => value
                .parse::<f64>()
                .map(CoercedValue::Float)
                .map_err(|_| format!("Cannot convert '{value}' to float")),
            "bool" => match value.to_ascii_lowercase().as_str() {
                "true" | "1" | "yes" | "on" => Ok(CoercedValue::Bool(true)),
                "false" | "0" | "no" | "off" | "" => Ok(CoercedValue::Bool(false)),
                _ => Err(format!("Cannot convert '{value}' to bool")),
            },
            "str" => Ok(CoercedValue::Str(value.to_string())),
            _ => Err(format!("Unknown target type: {target_type}")),
        }
    }
}

impl UtilityTrait for Coerce {
    fn utility_kind(&self) -> &'static str {
        "coerce"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn int_ok() {
        assert_eq!(Coerce::to("42", "int"), Ok(CoercedValue::Int(42)));
    }
    #[test]
    fn int_err() {
        assert!(Coerce::to("abc", "int").is_err());
    }
    #[test]
    fn float_ok() {
        assert_eq!(Coerce::to("2.5", "float"), Ok(CoercedValue::Float(2.5)));
    }
    #[test]
    fn bool_variants() {
        assert_eq!(Coerce::to("true", "bool"), Ok(CoercedValue::Bool(true)));
        assert_eq!(Coerce::to("1", "bool"), Ok(CoercedValue::Bool(true)));
        assert_eq!(Coerce::to("yes", "bool"), Ok(CoercedValue::Bool(true)));
        assert_eq!(Coerce::to("on", "bool"), Ok(CoercedValue::Bool(true)));
        assert_eq!(Coerce::to("false", "bool"), Ok(CoercedValue::Bool(false)));
        assert_eq!(Coerce::to("", "bool"), Ok(CoercedValue::Bool(false)));
    }
    #[test]
    fn bool_err() {
        assert!(Coerce::to("maybe", "bool").is_err());
    }
    #[test]
    fn str_ok() {
        assert_eq!(Coerce::to("hi", "str"), Ok(CoercedValue::Str("hi".into())));
    }
    #[test]
    fn unknown_type() {
        assert!(Coerce::to("x", "list").is_err());
    }
    #[test]
    fn utility_kind() {
        assert_eq!(Coerce.utility_kind(), "coerce");
    }
}
