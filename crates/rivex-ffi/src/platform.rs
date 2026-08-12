//! C-ABI export of the platform auto-detection result.
//!
//! Python (and any other C caller) can introspect what the
//! Rust core auto-detected for the host machine without having
//! to re-implement the probe logic on the SDK side. The result
//! is a single JSON blob returned as a `*mut c_char`; the caller
//! frees it with `rivex_string_free`.

use std::ffi::CString;
use std::os::raw::c_char;

use rivex_http::platform::{Engine, Platform};

/// Return a JSON blob describing the detected platform and
/// the tuning the Rust core will apply.
///
/// JSON shape:
///
/// ```json
/// {
///   "os": "linux",
///   "arch": "x86_64",
///   "cpu": {"count": 10, "cache_line_size": 64, "page_size": 4096},
///   "kernel_version": [5, 15, 0],
///   "features": {
///     "io_uring_runtime": true,
///     "accept4": true,
///     "tcp_quickack": true,
///     "so_incoming_cpu": true,
///     "so_reuseport": true,
///     "sendmmsg": true,
///     "tcp_nodelay": true,
///     "so_keepalive": true,
///     "madv_hugepage": true
///   },
///   "tuning": {
///     "workers": 10,
///     "backlog": 10240,
///     "so_sndbuf": 4194304,
///     "so_rcvbuf": 1048576,
///     "max_buf_size": 131072,
///     "engine": "async"
///   },
///   "recommended_engine": "async"
/// }
/// ```
///
/// The caller must free the returned pointer with
/// `rivex_string_free`. Returns null only if the JSON
/// construction itself fails (it never does, but the FFI
/// contract requires the option).
#[no_mangle]
pub extern "C" fn rivex_platform_detect_json() -> *mut c_char {
    let plat = Platform::detect();
    let tuning = plat.tuning();
    let kernel_json = match plat.kernel_version {
        Some((a, b, c)) => format!("[{}, {}, {}]", a, b, c),
        None => "null".to_string(),
    };
    let engine_str = match tuning.engine {
        Engine::IoUring => "io_uring",
        Engine::Async => "async",
        Engine::Sync => "sync",
    };
    let recommended_str = match plat.recommended_engine() {
        Engine::IoUring => "io_uring",
        Engine::Async => "async",
        Engine::Sync => "sync",
    };
    let json = format!(
        "{{\
         \"os\":\"{os}\",\
         \"arch\":\"{arch}\",\
         \"cpu\":{{\"count\":{n},\"cache_line_size\":{cl},\"page_size\":{ps}}},\
         \"kernel_version\":{kv},\
         \"features\":{{\
           \"io_uring_runtime\":{iur},\
           \"accept4\":{a4},\
           \"tcp_quickack\":{tqa},\
           \"so_incoming_cpu\":{sic},\
           \"so_reuseport\":{srp},\
           \"sendmmsg\":{sm},\
           \"tcp_nodelay\":{tn},\
           \"so_keepalive\":{sk},\
           \"madv_hugepage\":{mh}\
         }},\
         \"tuning\":{{\
           \"workers\":{w},\
           \"backlog\":{bl},\
           \"so_sndbuf\":{ss},\
           \"so_rcvbuf\":{sr},\
           \"max_buf_size\":{mb},\
           \"engine\":\"{eng}\"\
         }},\
         \"recommended_engine\":\"{rec}\"\
         }}",
        os = plat.os.as_str(),
        arch = plat.arch.as_str(),
        n = plat.cpu.cpu_count,
        cl = plat.cpu.cache_line_size,
        ps = plat.cpu.page_size,
        kv = kernel_json,
        iur = plat.features.io_uring_runtime,
        a4 = plat.features.accept4,
        tqa = plat.features.tcp_quickack,
        sic = plat.features.so_incoming_cpu,
        srp = plat.features.so_reuseport,
        sm = plat.features.sendmmsg,
        tn = plat.features.tcp_nodelay,
        sk = plat.features.so_keepalive,
        mh = plat.features.madv_hugepage,
        w = tuning.workers,
        bl = tuning.backlog,
        ss = tuning.so_sndbuf,
        sr = tuning.so_rcvbuf,
        mb = tuning.max_buf_size,
        eng = engine_str,
        rec = recommended_str,
    );
    match CString::new(json) {
        Ok(s) => s.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_json_is_valid() {
        let p = rivex_platform_detect_json();
        assert!(!p.is_null());
        // SAFETY: the pointer came from CString::into_raw and
        // is valid UTF-8 (we only built it from string
        // literals + format!).
        let s = unsafe {
            let cstr = std::ffi::CStr::from_ptr(p);
            let s = cstr.to_str().unwrap().to_string();
            rivex_http::platform::Platform::detect();
            // Free it.
            let _ = std::ffi::CString::from_raw(p);
            s
        };
        assert!(s.contains("\"os\":"));
        assert!(s.contains("\"tuning\":"));
        assert!(s.contains("\"recommended_engine\":"));
    }
}
