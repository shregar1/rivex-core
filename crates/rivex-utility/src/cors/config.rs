//! CORS configuration.

/// CORS configuration shared by the utility helpers and the
/// CORS middleware tier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CorsConfig {
    /// Origins that the server will respond to (exact match or
    /// `*` for any).
    pub allow_origins: Vec<String>,
    /// HTTP methods accepted for preflight.
    pub allow_methods: Vec<String>,
    /// HTTP request headers accepted for preflight.
    pub allow_headers: Vec<String>,
    /// Headers exposed to the browser.
    pub expose_headers: Vec<String>,
    /// Whether to set `Access-Control-Allow-Credentials: true`.
    pub allow_credentials: bool,
    /// `Access-Control-Max-Age` value (seconds).
    pub max_age: u32,
}

impl Default for CorsConfig {
    fn default() -> Self {
        Self {
            allow_origins: vec!["*".to_string()],
            allow_methods: vec![
                "GET".into(),
                "POST".into(),
                "PUT".into(),
                "DELETE".into(),
                "OPTIONS".into(),
            ],
            allow_headers: vec!["content-type".into(), "authorization".into()],
            expose_headers: Vec::new(),
            allow_credentials: false,
            max_age: 86400,
        }
    }
}
