use super::spec::*;
use indexmap::IndexMap;

pub struct OpenAPIBuilder {
    title: String,
    version: String,
    description: Option<String>,
    paths: IndexMap<String, PathItem>,
    servers: Vec<Server>,
    tags: Vec<Tag>,
    components: Components,
}

impl OpenAPIBuilder {
    pub fn new(title: &str, version: &str) -> Self {
        Self {
            title: title.to_string(),
            version: version.to_string(),
            description: None,
            paths: IndexMap::new(),
            servers: Vec::new(),
            tags: Vec::new(),
            components: Components::default(),
        }
    }

    pub fn description(mut self, desc: &str) -> Self {
        self.description = Some(desc.to_string());
        self
    }

    pub fn server(mut self, url: &str, description: Option<&str>) -> Self {
        self.servers.push(Server {
            url: url.to_string(),
            description: description.map(String::from),
        });
        self
    }

    pub fn tag(mut self, name: &str, description: Option<&str>) -> Self {
        self.tags.push(Tag {
            name: name.to_string(),
            description: description.map(String::from),
        });
        self
    }

    pub fn path_operation(mut self, path: &str, method: &str, operation: Operation) -> Self {
        let item = self.paths.entry(path.to_string()).or_default();
        item.set_operation(method, operation);
        self
    }

    pub fn component_schema(mut self, name: &str, schema: serde_json::Value) -> Self {
        self.components.schemas.insert(name.to_string(), schema);
        self
    }

    pub fn build(self) -> OpenAPI {
        OpenAPI {
            openapi: "3.1.0".to_string(),
            info: Info {
                title: self.title,
                version: self.version,
                description: self.description,
                license: None,
            },
            paths: self.paths,
            components: if self.components.schemas.is_empty() {
                None
            } else {
                Some(self.components)
            },
            servers: self.servers,
            tags: self.tags,
        }
    }
}

pub fn simple_operation(summary: &str) -> Operation {
    Operation {
        summary: Some(summary.to_string()),
        description: None,
        operation_id: None,
        tags: Vec::new(),
        parameters: Vec::new(),
        request_body: None,
        responses: {
            let mut r = IndexMap::new();
            r.insert(
                "200".to_string(),
                ResponseSpec {
                    description: "Successful response".to_string(),
                    content: IndexMap::new(),
                },
            );
            r
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_builder_basic() {
        let spec = OpenAPIBuilder::new("My API", "1.0").build();
        assert_eq!(spec.openapi, "3.1.0");
        assert_eq!(spec.info.title, "My API");
        assert_eq!(spec.info.version, "1.0");
    }

    #[test]
    fn test_builder_description() {
        let spec = OpenAPIBuilder::new("API", "1.0")
            .description("desc")
            .build();
        assert_eq!(spec.info.description, Some("desc".to_string()));
    }

    #[test]
    fn test_builder_server() {
        let spec = OpenAPIBuilder::new("API", "1.0")
            .server("http://localhost", Some("Dev"))
            .build();
        assert_eq!(spec.servers.len(), 1);
        assert_eq!(spec.servers[0].url, "http://localhost");
        assert_eq!(spec.servers[0].description, Some("Dev".to_string()));
    }

    #[test]
    fn test_builder_tag() {
        let spec = OpenAPIBuilder::new("API", "1.0")
            .tag("users", Some("User operations"))
            .build();
        assert_eq!(spec.tags.len(), 1);
        assert_eq!(spec.tags[0].name, "users");
        assert_eq!(
            spec.tags[0].description,
            Some("User operations".to_string())
        );
    }

    #[test]
    fn test_builder_path_operation() {
        let op = simple_operation("List users");
        let spec = OpenAPIBuilder::new("API", "1.0")
            .path_operation("/users", "GET", op)
            .build();
        assert!(spec.paths.contains_key("/users"));
        let item = &spec.paths["/users"];
        assert!(item.get.is_some());
        assert_eq!(
            item.get.as_ref().unwrap().summary,
            Some("List users".to_string())
        );
    }

    #[test]
    fn test_builder_component_schema() {
        let schema = json!({"type": "object", "properties": {"id": {"type": "integer"}}});
        let spec = OpenAPIBuilder::new("API", "1.0")
            .component_schema("User", schema.clone())
            .build();
        assert!(spec.components.is_some());
        let components = spec.components.unwrap();
        assert_eq!(components.schemas["User"], schema);
    }

    #[test]
    fn test_builder_no_components_when_empty() {
        let spec = OpenAPIBuilder::new("API", "1.0").build();
        assert!(spec.components.is_none());
    }

    #[test]
    fn test_simple_operation() {
        let op = simple_operation("Do something");
        assert_eq!(op.summary, Some("Do something".to_string()));
        assert!(op.responses.contains_key("200"));
        assert_eq!(op.responses["200"].description, "Successful response");
    }

    #[test]
    fn test_builder_chaining() {
        let spec = OpenAPIBuilder::new("Full API", "2.0")
            .description("A complete API")
            .server("http://localhost:8080", Some("Local"))
            .server("https://api.example.com", None)
            .tag("users", Some("User operations"))
            .tag("items", None)
            .path_operation("/users", "GET", simple_operation("List users"))
            .path_operation("/users", "POST", simple_operation("Create user"))
            .path_operation("/items", "GET", simple_operation("List items"))
            .component_schema("User", json!({"type": "object"}))
            .build();

        assert_eq!(spec.openapi, "3.1.0");
        assert_eq!(spec.info.title, "Full API");
        assert_eq!(spec.info.version, "2.0");
        assert_eq!(spec.info.description, Some("A complete API".to_string()));
        assert_eq!(spec.servers.len(), 2);
        assert_eq!(spec.tags.len(), 2);
        assert_eq!(spec.paths.len(), 2);
        assert!(spec.paths["/users"].get.is_some());
        assert!(spec.paths["/users"].post.is_some());
        assert!(spec.paths["/items"].get.is_some());
        assert!(spec.components.is_some());
    }
}
