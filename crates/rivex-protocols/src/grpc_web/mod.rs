//! gRPC-Web protocol frame encoder/decoder for browser clients.

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use rivex_http::{RivexResponse, StatusCode};

pub struct GrpcWebHandler;

impl GrpcWebHandler {
    /// Decodes an incoming gRPC-Web request body. Handles both binary and text (base64) encoding.
    pub fn decode_request(body: &[u8], is_text: bool) -> Result<Vec<u8>, String> {
        if is_text {
            let s = std::str::from_utf8(body).map_err(|e| e.to_string())?;
            BASE64.decode(s.trim()).map_err(|e| e.to_string())
        } else {
            Ok(body.to_vec())
        }
    }

    /// Encodes data into standard gRPC-Web wire frame format: 1 byte flag + 4 bytes big-endian length + payload.
    pub fn encode_frame(data: &[u8], compressed: bool) -> Vec<u8> {
        let mut frame = Vec::with_capacity(5 + data.len());
        frame.push(if compressed { 1 } else { 0 });
        let len = (data.len() as u32).to_be_bytes();
        frame.extend_from_slice(&len);
        frame.extend_from_slice(data);
        frame
    }

    /// Generates a valid gRPC-Web HTTP response carrying the framed binary payload.
    pub fn build_response(framed_data: Vec<u8>, is_text: bool) -> RivexResponse {
        let mut resp = RivexResponse::new(StatusCode::OK);
        if is_text {
            let encoded = BASE64.encode(&framed_data);
            resp.body = bytes::Bytes::from(encoded);
            resp.headers.insert(
                http::header::CONTENT_TYPE,
                http::HeaderValue::from_static("application/grpc-web-text"),
            );
        } else {
            resp.body = bytes::Bytes::from(framed_data);
            resp.headers.insert(
                http::header::CONTENT_TYPE,
                http::HeaderValue::from_static("application/grpc-web+proto"),
            );
        }
        resp.headers.insert(
            http::header::HeaderName::from_static("grpc-status"),
            http::HeaderValue::from_static("0"),
        );
        resp
    }
}
