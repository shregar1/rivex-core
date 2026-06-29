//! Helpers for converting between Rust Rivex types and C-ABI structs.
//!
//! Every allocation performed here uses [`Box`] or [`CString`] so that a
//! matching `_free` function on the other side of the FFI boundary can
//! reclaim the memory safely.

use std::ffi::CString;
use std::os::raw::c_char;
use std::ptr;

use rivex_http::{
    Bytes, HeaderMap, HeaderName, HeaderValue, RivexRequest, RivexResponse, StatusCode,
};

use crate::{RivexHeaderPair, RivexKeyValue, RivexRequestData, RivexResponseData};

// ---------------------------------------------------------------------------
// Small helpers
// ---------------------------------------------------------------------------

/// Create a [`CString`] from a `&str`, returning a raw pointer.
///
/// The caller is responsible for eventually freeing the pointer via
/// [`rivex_string_free`](crate::rivex_string_free) or by converting it back
/// into a `CString`.  If the string contains interior NUL bytes the NUL and
/// everything after it is silently truncated (this should never happen with
/// well-formed HTTP data).
pub(crate) fn str_to_c(s: &str) -> *const c_char {
    CString::new(s)
        .unwrap_or_else(|_| {
            // Truncate at the first interior NUL
            let bytes = s.as_bytes();
            let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
            CString::new(&bytes[..end]).expect("truncated string still contained NUL")
        })
        .into_raw() as *const c_char
}

/// Reconstitute and immediately drop a `CString` that was produced by
/// [`str_to_c`].  This is the inverse operation.
///
/// # Safety
/// `ptr` must have been produced by `CString::into_raw` and must not have
/// been freed already.
pub(crate) unsafe fn free_c_str(ptr: *const c_char) {
    if !ptr.is_null() {
        drop(CString::from_raw(ptr as *mut c_char));
    }
}

// ---------------------------------------------------------------------------
// RivexRequest  ->  RivexRequestData  (Rust -> C)
// ---------------------------------------------------------------------------

/// Convert a [`RivexRequest`] into a heap-allocated [`RivexRequestData`] that
/// can be passed across the C boundary.  Every pointer inside the struct is
/// individually heap-allocated so that [`free_request_data`] can free them
/// independently.
pub(crate) fn rivex_request_to_c(request: &RivexRequest) -> *mut RivexRequestData {
    let method = str_to_c(request.method.as_str());
    let path = str_to_c(request.path());
    let query_string = str_to_c(request.query_string());

    // Body — copy into a separate allocation so the C side has a stable pointer.
    let body_vec = request.body.to_vec();
    let body_len = body_vec.len();
    let body_boxed = body_vec.into_boxed_slice();
    let body_ptr = Box::into_raw(body_boxed) as *const u8;

    // Headers
    let header_pairs: Vec<RivexHeaderPair> = request
        .headers
        .iter()
        .map(|(name, value)| RivexHeaderPair {
            name: str_to_c(name.as_str()),
            value: str_to_c(value.to_str().unwrap_or("")),
        })
        .collect();
    let headers_len = header_pairs.len();
    let headers_boxed = header_pairs.into_boxed_slice();
    let headers_ptr = if headers_len > 0 {
        Box::into_raw(headers_boxed) as *const RivexHeaderPair
    } else {
        // Avoid leaking an empty box; just use a null pointer.
        let _ = headers_boxed;
        ptr::null()
    };

    // Path params
    let params: Vec<RivexKeyValue> = request
        .path_params
        .iter()
        .map(|(k, v)| RivexKeyValue {
            key: str_to_c(k),
            value: str_to_c(v),
        })
        .collect();
    let path_params_len = params.len();
    let params_boxed = params.into_boxed_slice();
    let path_params_ptr = if path_params_len > 0 {
        Box::into_raw(params_boxed) as *const RivexKeyValue
    } else {
        let _ = params_boxed;
        ptr::null()
    };

    // Client address
    let (client_host, client_port) = match request.remote_addr {
        Some(addr) => (str_to_c(&addr.ip().to_string()), addr.port()),
        None => (str_to_c(""), 0),
    };

    Box::into_raw(Box::new(RivexRequestData {
        method,
        path,
        query_string,
        body: body_ptr,
        body_len,
        headers: headers_ptr,
        headers_len,
        path_params: path_params_ptr,
        path_params_len,
        client_host,
        client_port,
    }))
}

// ---------------------------------------------------------------------------
// RivexRequestData  (free)
// ---------------------------------------------------------------------------

/// Free every allocation inside a [`RivexRequestData`] and the struct itself.
///
/// # Safety
/// `data` must have been produced by [`rivex_request_to_c`] and must not have
/// been freed already.
pub(crate) unsafe fn free_request_data(data: *mut RivexRequestData) {
    if data.is_null() {
        return;
    }
    let data = Box::from_raw(data);

    free_c_str(data.method);
    free_c_str(data.path);
    free_c_str(data.query_string);
    free_c_str(data.client_host);

    // Body
    if !data.body.is_null() && data.body_len > 0 {
        let slice = std::slice::from_raw_parts_mut(data.body as *mut u8, data.body_len);
        drop(Box::from_raw(slice as *mut [u8]));
    }

    // Headers
    if !data.headers.is_null() && data.headers_len > 0 {
        let slice = std::slice::from_raw_parts(data.headers, data.headers_len);
        for h in slice {
            free_c_str(h.name);
            free_c_str(h.value);
        }
        let raw =
            std::slice::from_raw_parts_mut(data.headers as *mut RivexHeaderPair, data.headers_len);
        drop(Box::from_raw(raw as *mut [RivexHeaderPair]));
    }

    // Path params
    if !data.path_params.is_null() && data.path_params_len > 0 {
        let slice = std::slice::from_raw_parts(data.path_params, data.path_params_len);
        for kv in slice {
            free_c_str(kv.key);
            free_c_str(kv.value);
        }
        let raw = std::slice::from_raw_parts_mut(
            data.path_params as *mut RivexKeyValue,
            data.path_params_len,
        );
        drop(Box::from_raw(raw as *mut [RivexKeyValue]));
    }
}

// ---------------------------------------------------------------------------
// RivexResponseData  ->  RivexResponse  (C -> Rust)
// ---------------------------------------------------------------------------

/// Convert a [`RivexResponseData`] produced by the C handler callback back
/// into a Rust [`RivexResponse`].  This copies all data out of the C struct
/// so the caller is free to deallocate it afterwards.
///
/// # Safety
/// All pointers inside `data` must be valid for the stated lengths.
pub(crate) unsafe fn c_response_to_rivex(data: &RivexResponseData) -> RivexResponse {
    let status =
        StatusCode::from_u16(data.status_code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

    // Body
    let body = if !data.body.is_null() && data.body_len > 0 {
        Bytes::copy_from_slice(std::slice::from_raw_parts(data.body, data.body_len))
    } else {
        Bytes::new()
    };

    // Headers
    let mut headers = HeaderMap::new();
    if !data.headers.is_null() && data.headers_len > 0 {
        let header_slice = std::slice::from_raw_parts(data.headers, data.headers_len);
        for h in header_slice {
            if h.name.is_null() || h.value.is_null() {
                continue;
            }
            let name_str = std::ffi::CStr::from_ptr(h.name).to_str().unwrap_or("");
            let value_str = std::ffi::CStr::from_ptr(h.value).to_str().unwrap_or("");
            if let (Ok(name), Ok(value)) = (
                HeaderName::from_bytes(name_str.as_bytes()),
                HeaderValue::from_str(value_str),
            ) {
                headers.append(name, value);
            }
        }
    }

    let mut response = RivexResponse::new(status).with_body(body);
    for (name, value) in headers.iter() {
        response.headers.append(name.clone(), value.clone());
    }
    response
}

// ---------------------------------------------------------------------------
// Convenience: build a RivexResponseData in Rust
// ---------------------------------------------------------------------------

/// Build a heap-allocated [`RivexResponseData`] with the given status, body,
/// and optional content-type header.  Used by [`rivex_response_json`] and
/// [`rivex_response_text`].
pub(crate) fn build_response_data(
    status_code: u16,
    body_bytes: &[u8],
    content_type: &str,
) -> *mut RivexResponseData {
    // Copy body into its own heap allocation.
    let body_vec = body_bytes.to_vec().into_boxed_slice();
    let body_len = body_vec.len();
    let body_ptr = Box::into_raw(body_vec) as *const u8;

    // Single Content-Type header
    let header = RivexHeaderPair {
        name: str_to_c("content-type"),
        value: str_to_c(content_type),
    };
    let headers_boxed = vec![header].into_boxed_slice();
    let headers_ptr = Box::into_raw(headers_boxed) as *const RivexHeaderPair;

    Box::into_raw(Box::new(RivexResponseData {
        status_code,
        body: body_ptr,
        body_len,
        headers: headers_ptr,
        headers_len: 1,
    }))
}

/// Free every allocation inside a [`RivexResponseData`] and the struct itself.
///
/// # Safety
/// `data` must have been produced by [`build_response_data`] (or equivalent)
/// and must not have been freed already.
pub(crate) unsafe fn free_response_data(data: *mut RivexResponseData) {
    if data.is_null() {
        return;
    }
    let data = Box::from_raw(data);

    // Body
    if !data.body.is_null() && data.body_len > 0 {
        let slice = std::slice::from_raw_parts_mut(data.body as *mut u8, data.body_len);
        drop(Box::from_raw(slice as *mut [u8]));
    }

    // Headers
    if !data.headers.is_null() && data.headers_len > 0 {
        let slice = std::slice::from_raw_parts(data.headers, data.headers_len);
        for h in slice {
            free_c_str(h.name);
            free_c_str(h.value);
        }
        let raw =
            std::slice::from_raw_parts_mut(data.headers as *mut RivexHeaderPair, data.headers_len);
        drop(Box::from_raw(raw as *mut [RivexHeaderPair]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivex_http::{Bytes, HeaderMap, HeaderName, HeaderValue, Method, RivexRequest};
    use std::collections::HashMap;

    #[test]
    fn test_str_to_c_roundtrip() {
        let original = "hello world";
        let c_ptr = str_to_c(original);
        let recovered = unsafe { std::ffi::CStr::from_ptr(c_ptr).to_str().unwrap() };
        assert_eq!(original, recovered);
        unsafe { free_c_str(c_ptr) };
    }

    #[test]
    fn test_str_to_c_empty() {
        let c_ptr = str_to_c("");
        let recovered = unsafe { std::ffi::CStr::from_ptr(c_ptr).to_str().unwrap() };
        assert_eq!("", recovered);
        unsafe { free_c_str(c_ptr) };
    }

    #[test]
    fn test_request_to_c_and_free() {
        let mut headers = HeaderMap::new();
        headers.insert(
            HeaderName::from_static("content-type"),
            HeaderValue::from_static("application/json"),
        );
        let mut path_params = HashMap::new();
        path_params.insert("id".to_string(), "42".to_string());
        let request = RivexRequest::new(
            Method::POST,
            "/users/42?verbose=true".parse().unwrap(),
            headers,
            Bytes::from_static(b"{\"name\":\"test\"}"),
        )
        .with_path_params(path_params)
        .with_remote_addr("127.0.0.1:9999".parse().unwrap());

        let c_data = rivex_request_to_c(&request);
        assert!(!c_data.is_null());

        unsafe {
            let data = &*c_data;
            let method = std::ffi::CStr::from_ptr(data.method).to_str().unwrap();
            assert_eq!(method, "POST");
            let path = std::ffi::CStr::from_ptr(data.path).to_str().unwrap();
            assert_eq!(path, "/users/42");
            let qs = std::ffi::CStr::from_ptr(data.query_string)
                .to_str()
                .unwrap();
            assert_eq!(qs, "verbose=true");
            assert_eq!(data.body_len, 15);
            assert_eq!(data.headers_len, 1);
            assert_eq!(data.path_params_len, 1);
            assert_eq!(data.client_port, 9999);

            free_request_data(c_data);
        }
    }

    #[test]
    fn test_c_response_to_rivex_empty() {
        let resp_data = RivexResponseData {
            status_code: 204,
            body: ptr::null(),
            body_len: 0,
            headers: ptr::null(),
            headers_len: 0,
        };
        let response = unsafe { c_response_to_rivex(&resp_data) };
        assert_eq!(response.status, StatusCode::from_u16(204).unwrap());
        assert!(response.body.is_empty());
    }

    #[test]
    fn test_build_and_free_response_data() {
        let body = b"hello";
        let data = build_response_data(200, body, "text/plain");
        assert!(!data.is_null());
        unsafe {
            let d = &*data;
            assert_eq!(d.status_code, 200);
            assert_eq!(d.body_len, 5);
            assert_eq!(d.headers_len, 1);
            free_response_data(data);
        }
    }
}
