use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenAPI {
    pub openapi: String,
    pub info: Info,
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub paths: IndexMap<String, PathItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub components: Option<Components>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub servers: Vec<Server>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Tag>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Info {
    pub title: String,
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<License>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct License {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Server {
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PathItem {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub get: Option<Operation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post: Option<Operation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub put: Option<Operation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delete: Option<Operation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch: Option<Operation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<Operation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Operation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Operation {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<Parameter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_body: Option<RequestBody>,
    pub responses: IndexMap<String, ResponseSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Parameter {
    pub name: String,
    #[serde(rename = "in")]
    pub location: ParameterLocation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub required: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParameterLocation {
    Query,
    Path,
    Header,
    Cookie,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestBody {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub content: IndexMap<String, MediaType>,
    #[serde(default)]
    pub required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaType {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseSpec {
    pub description: String,
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub content: IndexMap<String, MediaType>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Components {
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub schemas: IndexMap<String, serde_json::Value>,
}

impl PathItem {
    pub fn set_operation(&mut self, method: &str, op: Operation) {
        match method.to_uppercase().as_str() {
            "GET" => self.get = Some(op),
            "POST" => self.post = Some(op),
            "PUT" => self.put = Some(op),
            "DELETE" => self.delete = Some(op),
            "PATCH" => self.patch = Some(op),
            "HEAD" => self.head = Some(op),
            "OPTIONS" => self.options = Some(op),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use indexmap::IndexMap;

    fn make_op(summary: &str) -> Operation {
        Operation {
            summary: Some(summary.to_string()),
            description: None,
            operation_id: None,
            tags: Vec::new(),
            parameters: Vec::new(),
            request_body: None,
            responses: IndexMap::new(),
        }
    }

    #[test]
    fn test_path_item_set_operation_get() {
        let mut item = PathItem::default();
        item.set_operation("GET", make_op("get op"));
        assert!(item.get.is_some());
        assert_eq!(item.get.unwrap().summary, Some("get op".to_string()));
    }

    #[test]
    fn test_path_item_set_operation_post() {
        let mut item = PathItem::default();
        item.set_operation("POST", make_op("post op"));
        assert!(item.post.is_some());
        assert_eq!(item.post.unwrap().summary, Some("post op".to_string()));
    }

    #[test]
    fn test_path_item_set_operation_put() {
        let mut item = PathItem::default();
        item.set_operation("PUT", make_op("put op"));
        assert!(item.put.is_some());
        assert_eq!(item.put.unwrap().summary, Some("put op".to_string()));
    }

    #[test]
    fn test_path_item_set_operation_delete() {
        let mut item = PathItem::default();
        item.set_operation("DELETE", make_op("delete op"));
        assert!(item.delete.is_some());
        assert_eq!(item.delete.unwrap().summary, Some("delete op".to_string()));
    }

    #[test]
    fn test_path_item_set_operation_unknown() {
        let mut item = PathItem::default();
        item.set_operation("FOOBAR", make_op("unknown op"));
        assert!(item.get.is_none());
        assert!(item.post.is_none());
        assert!(item.put.is_none());
        assert!(item.delete.is_none());
        assert!(item.patch.is_none());
        assert!(item.head.is_none());
        assert!(item.options.is_none());
    }

    #[test]
    fn test_path_item_set_operation_case_insensitive() {
        let mut item = PathItem::default();
        item.set_operation("get", make_op("lowercase get"));
        assert!(item.get.is_some());
        assert_eq!(item.get.unwrap().summary, Some("lowercase get".to_string()));
    }

    #[test]
    fn test_openapi_serialization() {
        let spec = OpenAPI {
            openapi: "3.1.0".to_string(),
            info: Info {
                title: "Test API".to_string(),
                version: "1.0".to_string(),
                description: None,
                license: None,
            },
            paths: IndexMap::new(),
            components: None,
            servers: Vec::new(),
            tags: Vec::new(),
        };
        let json = serde_json::to_value(&spec).unwrap();
        assert_eq!(json["openapi"], "3.1.0");
        assert_eq!(json["info"]["title"], "Test API");
        assert_eq!(json["info"]["version"], "1.0");
        // Empty paths, servers, tags should be omitted via skip_serializing_if
        assert!(json.get("paths").is_none() || json["paths"].as_object().unwrap().is_empty());
        assert!(json.get("servers").is_none());
        assert!(json.get("tags").is_none());
        assert!(json.get("components").is_none());
    }

    #[test]
    fn test_openapi_roundtrip() {
        let mut paths = IndexMap::new();
        let mut path_item = PathItem::default();
        path_item.set_operation("GET", make_op("list"));
        paths.insert("/users".to_string(), path_item);

        let spec = OpenAPI {
            openapi: "3.1.0".to_string(),
            info: Info {
                title: "Roundtrip API".to_string(),
                version: "2.0".to_string(),
                description: Some("A test".to_string()),
                license: None,
            },
            paths,
            components: None,
            servers: vec![Server {
                url: "http://localhost".to_string(),
                description: Some("Dev".to_string()),
            }],
            tags: vec![Tag {
                name: "users".to_string(),
                description: Some("User ops".to_string()),
            }],
        };

        let json_str = serde_json::to_string(&spec).unwrap();
        let deserialized: OpenAPI = serde_json::from_str(&json_str).unwrap();

        assert_eq!(deserialized.openapi, spec.openapi);
        assert_eq!(deserialized.info.title, spec.info.title);
        assert_eq!(deserialized.info.version, spec.info.version);
        assert_eq!(deserialized.info.description, spec.info.description);
        assert_eq!(deserialized.servers.len(), 1);
        assert_eq!(deserialized.servers[0].url, "http://localhost");
        assert_eq!(deserialized.tags.len(), 1);
        assert_eq!(deserialized.tags[0].name, "users");
        assert!(deserialized.paths.contains_key("/users"));
        assert!(deserialized.paths["/users"].get.is_some());
    }

    #[test]
    fn test_parameter_location_serialization() {
        let loc = ParameterLocation::Query;
        let json = serde_json::to_value(&loc).unwrap();
        assert_eq!(json, "query");

        let loc = ParameterLocation::Path;
        let json = serde_json::to_value(&loc).unwrap();
        assert_eq!(json, "path");

        let loc = ParameterLocation::Header;
        let json = serde_json::to_value(&loc).unwrap();
        assert_eq!(json, "header");

        let loc = ParameterLocation::Cookie;
        let json = serde_json::to_value(&loc).unwrap();
        assert_eq!(json, "cookie");
    }

    #[test]
    fn test_components_default() {
        let components = Components::default();
        assert!(components.schemas.is_empty());
    }
}
