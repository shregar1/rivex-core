use crate::abstraction::ConstantTrait;

use super::abstraction::WebSocketConstantTrait;

pub struct WebSocketMethod;

impl WebSocketMethod {
    pub const GET: &str = "GET";
    pub const CONNECT: &str = "CONNECT";
    pub const DISCONNECT: &str = "DISCONNECT";
}

impl ConstantTrait for WebSocketMethod {
    fn kind(&self) -> &'static str {
        "WebSocketMethod"
    }
}

impl WebSocketConstantTrait for WebSocketMethod {
    fn ws_kind(&self) -> &'static str {
        "method"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_methods() {
        assert_eq!(WebSocketMethod::GET, "GET");
        assert_eq!(WebSocketMethod::CONNECT, "CONNECT");
        assert_eq!(WebSocketMethod::DISCONNECT, "DISCONNECT");
    }
}
