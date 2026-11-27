//! AsyncAPI 2.6.0 specification generator for WebSocket routes.

use serde::Serialize;

/// Represents an AsyncAPI 2.6.0 specification.
#[derive(Debug, Clone, Serialize)]
pub struct AsyncAPISpec {
    pub asyncapi: String,
    pub info: Info,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub servers: Option<Vec<Server>>,
    pub channels: std::collections::HashMap<String, ChannelItem>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Info {
    pub title: String,
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Server {
    pub url: String,
    pub protocol: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChannelItem {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub subscribe: Message,
    #[serde(default)]
    pub publish: Message,
}

#[derive(Debug, Clone, Serialize)]
pub struct Message {
    pub message: MessageDetails,
}

impl Default for Message {
    fn default() -> Self {
        Self {
            message: MessageDetails {
                content_type: "application/json".to_string(),
                payload: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "text": {"type": "string", "description": "Text message frame"},
                        "data": {"type": "string", "description": "Binary message frame"},
                    }
                }),
            },
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct MessageDetails {
    #[serde(rename = "contentType")]
    pub content_type: String,
    pub payload: serde_json::Value,
}

/// A simplified route descriptor for spec generation.
/// Matches the shape Python's `ws_routes` list provides.
pub struct WsRoute {
    pub path: String,
    pub description: Option<String>,
    pub summary: Option<String>,
}

/// Generate an AsyncAPI 2.6.0 spec from a list of WebSocket routes.
pub fn generate_asyncapi(
    title: &str,
    version: &str,
    description: Option<&str>,
    routes: &[WsRoute],
    servers: Vec<Server>,
) -> AsyncAPISpec {
    let mut channels = std::collections::HashMap::new();

    for route in routes {
        let channel_name = route
            .path
            .strip_prefix('/')
            .unwrap_or(&route.path)
            .replace('/', ".");

        let desc = route
            .description
            .clone()
            .or_else(|| route.summary.clone());

        channels.insert(
            channel_name,
            ChannelItem {
                description: desc,
                subscribe: Message::default(),
                publish: Message::default(),
            },
        );
    }

    AsyncAPISpec {
        asyncapi: "2.6.0".to_string(),
        info: Info {
            title: title.to_string(),
            version: version.to_string(),
            description: description.map(String::from),
        },
        servers: if servers.is_empty() { None } else { Some(servers) },
        channels,
    }
}

/// Build an HTML page that renders the AsyncAPI spec using the
/// AsyncAPI Studio web component.
pub fn build_asyncapi_html(asyncapi_url: &str, title: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html>
<head>
    <title>{title}</title>
    <meta charset="utf-8"/>
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <style>
        body {{ margin: 0; padding: 0; }}
        asyncapi-component {{ display: block; height: 100vh; }}
    </style>
</head>
<body>
    <asyncapi-component
        schemaUrl="{asyncapi_url}"
        cssImport="https://unpkg.com/@asyncapi/react-component@latest/styles/default.css"
    ></asyncapi-component>
    <script src="https://unpkg.com/@asyncapi/web-component@latest/lib/asyncapi-web-component.js"></script>
</body>
</html>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_asyncapi_empty() {
        let spec = generate_asyncapi("Test API", "1.0", None, &[], vec![]);
        assert_eq!(spec.asyncapi, "2.6.0");
        assert_eq!(spec.info.title, "Test API");
        assert_eq!(spec.info.version, "1.0");
        assert!(spec.channels.is_empty());
    }

    #[test]
    fn test_generate_asyncapi_with_routes() {
        let routes = vec![
            WsRoute {
                path: "/chat".to_string(),
                description: None,
                summary: Some("Chat channel".to_string()),
            },
            WsRoute {
                path: "/notifications".to_string(),
                description: Some("User notifications".to_string()),
                summary: None,
            },
        ];
        let spec = generate_asyncapi("WS API", "2.0", Some("WebSocket API"), &routes, vec![]);
        assert_eq!(spec.channels.len(), 2);
        assert!(spec.channels.contains_key("chat"));
        assert!(spec.channels.contains_key("notifications"));
        assert_eq!(
            spec.info.description,
            Some("WebSocket API".to_string())
        );
    }

    #[test]
    fn test_generate_asyncapi_with_servers() {
        let servers = vec![Server {
            url: "wss://api.example.com/ws".to_string(),
            protocol: "wss".to_string(),
            description: Some("Production".to_string()),
        }];
        let spec = generate_asyncapi("API", "1.0", None, &[], servers);
        assert!(spec.servers.is_some());
        assert_eq!(spec.servers.as_ref().unwrap().len(), 1);
    }

    #[test]
    fn test_build_asyncapi_html() {
        let html = build_asyncapi_html("/asyncapi.json", "My API");
        assert!(html.contains("asyncapi-component"));
        assert!(html.contains("schemaUrl=\"/asyncapi.json\""));
        assert!(html.contains("My API"));
    }
}
