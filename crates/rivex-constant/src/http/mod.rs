pub mod abstraction;
pub mod chunk;
pub mod request;
pub mod response;
pub mod server;

pub use abstraction::HTTPConstantTrait;

use http::{header::HeaderName, Method};

pub fn header_name(s: &str) -> Option<HeaderName> {
    HeaderName::from_bytes(s.as_bytes()).ok()
}

pub fn method_from_str(s: &str) -> Option<Method> {
    match s {
        "GET" => Some(Method::GET),
        "HEAD" => Some(Method::HEAD),
        "POST" => Some(Method::POST),
        "PUT" => Some(Method::PUT),
        "DELETE" => Some(Method::DELETE),
        "CONNECT" => Some(Method::CONNECT),
        "OPTIONS" => Some(Method::OPTIONS),
        "TRACE" => Some(Method::TRACE),
        "PATCH" => Some(Method::PATCH),
        _ => None,
    }
}
