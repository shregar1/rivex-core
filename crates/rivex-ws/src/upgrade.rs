use base64::Engine;
use http::{HeaderMap, HeaderValue, StatusCode};
use sha1::{Digest, Sha1};

// The WebSocket "magic" GUID from RFC 6455 §1.3 / §4.2.2. Concatenated
// onto the client's ``Sec-WebSocket-Key`` and SHA-1'd to produce the
// server's ``Sec-WebSocket-Accept``. The exact string matters — every
// real WebSocket client validates the accept value against this and
// rejects the handshake if it's off by a byte.
const WS_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

pub struct WebSocketUpgrade {
    accept_key: String,
    protocols: Vec<String>,
}

impl WebSocketUpgrade {
    pub fn from_headers(headers: &HeaderMap) -> Option<Self> {
        let upgrade = headers.get("upgrade")?.to_str().ok()?;
        if !upgrade.eq_ignore_ascii_case("websocket") {
            return None;
        }

        let connection = headers.get("connection")?.to_str().ok()?;
        if !connection
            .split(',')
            .any(|v| v.trim().eq_ignore_ascii_case("upgrade"))
        {
            return None;
        }

        let ws_key = headers.get("sec-websocket-key")?.to_str().ok()?;
        let version = headers.get("sec-websocket-version")?.to_str().ok()?;
        if version != "13" {
            return None;
        }

        let accept_key = compute_accept_key(ws_key);

        let protocols = headers
            .get("sec-websocket-protocol")
            .and_then(|v| v.to_str().ok())
            .map(|v| v.split(',').map(|s| s.trim().to_string()).collect())
            .unwrap_or_default();

        Some(Self {
            accept_key,
            protocols,
        })
    }

    pub fn requested_protocols(&self) -> &[String] {
        &self.protocols
    }

    pub fn response_headers(&self, protocol: Option<&str>) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert("upgrade", HeaderValue::from_static("websocket"));
        headers.insert("connection", HeaderValue::from_static("Upgrade"));
        headers.insert(
            "sec-websocket-accept",
            HeaderValue::from_str(&self.accept_key).unwrap(),
        );
        if let Some(proto) = protocol {
            if let Ok(val) = HeaderValue::from_str(proto) {
                headers.insert("sec-websocket-protocol", val);
            }
        }
        headers
    }

    pub fn response_status() -> StatusCode {
        StatusCode::SWITCHING_PROTOCOLS
    }
}

pub fn compute_accept_key(key: &str) -> String {
    let mut hasher = Sha1::new();
    hasher.update(key.as_bytes());
    hasher.update(WS_GUID.as_bytes());
    let hash = hasher.finalize();
    base64::engine::general_purpose::STANDARD.encode(hash)
}

/// Check whether a list of header tuples indicates a WebSocket upgrade
/// request. Used by Python's low-level `websocket.py` for non-ASGI paths.
/// The headers should be `[(name, value), ...]` — case-insensitive name
/// lookup.
pub fn is_websocket_upgrade(headers: &[(impl AsRef<str>, impl AsRef<str>)]) -> bool {
    let mut upgrade = false;
    let mut connection_upgrade = false;
    for (k, v) in headers {
        let key = k.as_ref().to_ascii_lowercase();
        if key == "upgrade" && v.as_ref().to_ascii_lowercase() == "websocket" {
            upgrade = true;
        }
        if key == "connection" && v.as_ref().to_ascii_lowercase().contains("upgrade") {
            connection_upgrade = true;
        }
    }
    upgrade && connection_upgrade
}
