//! GraphQL protocol handler for Rivex.

use rivex_http::{RivexResponse, StatusCode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphQLRequest {
    pub query: String,
    #[serde(default)]
    pub operation_name: Option<String>,
    #[serde(default)]
    pub variables: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphQLResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<serde_json::Value>>,
}

pub struct GraphQLServer<F> {
    executor: F,
    graphiql_enabled: bool,
}

impl<F> GraphQLServer<F>
where
    F: Fn(GraphQLRequest) -> GraphQLResponse + Send + Sync + 'static,
{
    pub fn new(executor: F) -> Self {
        Self {
            executor,
            graphiql_enabled: true,
        }
    }

    pub fn with_graphiql(mut self, enabled: bool) -> Self {
        self.graphiql_enabled = enabled;
        self
    }

    pub fn handle_post(&self, body: &[u8]) -> RivexResponse {
        match serde_json::from_slice::<GraphQLRequest>(body) {
            Ok(req) => {
                let res = (self.executor)(req);
                let mut resp = RivexResponse::new(StatusCode::OK);
                resp.body = bytes::Bytes::from(serde_json::to_string(&res).unwrap_or_default());
                resp.headers.insert(
                    http::header::CONTENT_TYPE,
                    http::HeaderValue::from_static("application/json"),
                );
                resp
            }
            Err(_) => {
                let mut resp = RivexResponse::new(StatusCode::BAD_REQUEST);
                resp.body = bytes::Bytes::from(r#"{"errors":[{"message":"Invalid GraphQL JSON body"}]}"#);
                resp.headers.insert(
                    http::header::CONTENT_TYPE,
                    http::HeaderValue::from_static("application/json"),
                );
                resp
            }
        }
    }

    pub fn render_graphiql(&self) -> RivexResponse {
        let html = r#"<!DOCTYPE html>
<html>
<head>
    <title>Rivex GraphiQL</title>
    <link rel="stylesheet" href="https://unpkg.com/graphiql/graphiql.min.css" />
</head>
<body style="margin: 0;">
    <div id="graphiql" style="height: 100vh;"></div>
    <script src="https://unpkg.com/react/umd/react.production.min.js"></script>
    <script src="https://unpkg.com/react-dom/umd/react-dom.production.min.js"></script>
    <script src="https://unpkg.com/graphiql/graphiql.min.js"></script>
    <script>
        ReactDOM.render(
            React.createElement(GraphiQL, { fetcher: GraphiQL.createFetcher({ url: '/graphql' }) }),
            document.getElementById('graphiql')
        );
    </script>
</body>
</html>"#;
        let mut resp = RivexResponse::new(StatusCode::OK);
        resp.body = bytes::Bytes::from(html);
        resp.headers.insert(
            http::header::CONTENT_TYPE,
            http::HeaderValue::from_static("text/html; charset=utf-8"),
        );
        resp
    }
}
