use crate::abstraction::ConstantTrait;

use super::super::abstraction::GraphQlConstantTrait;
use super::abstraction::GraphQlStatusConstantTrait;

pub struct GraphQlStatusDescription;

impl GraphQlStatusDescription {
    pub const OK: &str = "Successful GraphQL operation — response body contains `data` and may also contain `errors`.";
    pub const BAD_REQUEST: &str = "The request was malformed — the GraphQL document could not be parsed or arguments failed validation.";
    pub const UNAUTHORIZED: &str = "Authentication is required to perform this operation.";
    pub const FORBIDDEN: &str = "The authenticated user is not permitted to perform this operation.";
    pub const NOT_FOUND: &str = "The endpoint or operation does not exist.";
    pub const METHOD_NOT_ALLOWED: &str = "The HTTP method is not supported for this endpoint.";
    pub const NOT_ACCEPTABLE: &str = "The server cannot produce a response matching the client's Accept header.";
    pub const REQUEST_TIMEOUT: &str = "The GraphQL operation took too long and was aborted.";
    pub const PAYLOAD_TOO_LARGE: &str = "The GraphQL query or batch exceeded the configured size limit.";
    pub const UNSUPPORTED_MEDIA_TYPE: &str = "The request body uses an unsupported media type (typically non-JSON).";
    pub const TOO_MANY_REQUESTS: &str = "Rate limit exceeded for this client.";
    pub const INTERNAL_SERVER_ERROR: &str = "An unexpected error occurred inside the GraphQL server.";
    pub const BAD_GATEWAY: &str = "An upstream service returned an invalid response.";
    pub const SERVICE_UNAVAILABLE: &str = "The service is temporarily unable to handle the request.";
    pub const GATEWAY_TIMEOUT: &str = "An upstream service did not respond in time.";
}

impl ConstantTrait for GraphQlStatusDescription {
    fn kind(&self) -> &'static str {
        "GraphQlStatusDescription"
    }
}

impl GraphQlConstantTrait for GraphQlStatusDescription {
    fn gql_kind(&self) -> &'static str {
        "status"
    }
}

impl GraphQlStatusConstantTrait for GraphQlStatusDescription {
    fn status_kind(&self) -> &'static str {
        "description"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_descriptions_non_empty() {
        assert!(!GraphQlStatusDescription::OK.is_empty());
        assert!(!GraphQlStatusDescription::BAD_REQUEST.is_empty());
        assert!(!GraphQlStatusDescription::INTERNAL_SERVER_ERROR.is_empty());
    }
}
