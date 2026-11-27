//! Zero-copy file-to-socket I/O for Rivex (io_uring on Linux).
//!
//! Provides `sendfile_to_socket()` and `splice()` for efficient
//! static file serving without copying through user space.
//!
//! On Linux the `sendfile(2)` syscall performs a kernel-level
//! copy from a file descriptor directly into a socket buffer.
//! On non-Linux platforms the functions fall back to
//! `std::fs::read` + `TcpStream::write_all`.
//!
//! # Feature gate
//!
//! `#[cfg(feature = "io-uring")]` — only active when the Cargo
//! feature is enabled.

use std::io;
use std::os::fd::{AsRawFd, FromRawFd};
use std::path::Path;

/// Send the content of a regular file to a TCP socket using
/// `sendfile(2)` (Linux) or fallback (other platforms).
///
/// Returns the number of bytes sent.
///
/// # Example
///
/// ```ignore
/// use rivex_extras::plugins::io_uring::sendfile_to_socket;
/// let n = sendfile_to_socket(&stream, "/var/www/index.html")?;
/// ```
pub fn sendfile_to_socket(
    socket: &impl AsRawFd,
    path: &Path,
) -> io::Result<u64> {
    let socket_fd = socket.as_raw_fd();

    cfg_if::cfg_if! {
        if #[cfg(target_os = "linux")] {
            let file = std::fs::File::open(path)?;
            // Linux sendfile(2) — zero-copy kernel transfer.
            #[allow(unused_variables)]
            let file_fd = file.as_raw_fd();
            let file_len = file.metadata()?.len();
            let mut offset: i64 = 0;
            let mut total: u64 = 0;
            loop {
                let remaining = file_len.saturating_sub(total);
                if remaining == 0 {
                    break;
                }
                let n = unsafe {
                    libc::sendfile(
                        socket_fd,
                        file_fd,
                        &mut offset,
                        remaining.min(0x7fffffff) as usize,
                    )
                };
                if n < 0 {
                    let err = io::Error::last_os_error();
                    if err.kind() == io::ErrorKind::WouldBlock {
                        continue;
                    }
                    return Err(err);
                }
                if n == 0 {
                    break;
                }
                total += n as u64;
            }
            Ok(total)
        } else {
            // Fallback: read into user-space and write.
            let buf = std::fs::read(path)?;
            use std::io::Write;
            // SAFETY: we only write through the raw fd, we don't
            // close it (ManuallyDrop prevents closing).
            let mut writer = unsafe { std::fs::File::from_raw_fd(socket_fd) };
            writer.write_all(&buf)?;
            let _ = std::mem::ManuallyDrop::new(writer);
            Ok(buf.len() as u64)
        }
    }
}

/// Move data between two file descriptors using `splice(2)` (Linux)
/// or a read+write fallback.
pub fn splice(
    fd_in: &impl AsRawFd,
    fd_out: &impl AsRawFd,
    len: usize,
) -> io::Result<usize> {
    cfg_if::cfg_if! {
        if #[cfg(target_os = "linux")] {
            let in_fd = fd_in.as_raw_fd();
            let out_fd = fd_out.as_raw_fd();
            let mut remaining = len;
            let mut total = 0usize;

            loop {
                if remaining == 0 {
                    break;
                }
                let chunk = remaining.min(0x7fffffff);
                let n = unsafe {
                    libc::splice(
                        in_fd,
                        std::ptr::null_mut(),
                        out_fd,
                        std::ptr::null_mut(),
                        chunk,
                        libc::SPLICE_F_MOVE | libc::SPLICE_F_MORE,
                    )
                };
                if n < 0 {
                    let err = io::Error::last_os_error();
                    if err.kind() == io::ErrorKind::WouldBlock {
                        continue;
                    }
                    return Err(err);
                }
                if n == 0 {
                    break;
                }
                total += n as usize;
                remaining = remaining.saturating_sub(n as usize);
            }
            Ok(total)
        } else {
            // fallback: read + write
            let mut buf = vec![0u8; len.min(65536)];
            use std::io::Read;
            // SAFETY: we do not close the fd (ManuallyDrop).
            let mut reader = unsafe { std::fs::File::from_raw_fd(fd_in.as_raw_fd()) };
            let n = reader.read(&mut buf)?;
            let _ = std::mem::ManuallyDrop::new(reader);
            use std::io::Write;
            let mut writer = unsafe { std::fs::File::from_raw_fd(fd_out.as_raw_fd()) };
            writer.write_all(&buf[..n])?;
            let _ = std::mem::ManuallyDrop::new(writer);
            Ok(n)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::io::Write;
    use std::net::TcpListener;

    // Helper: temp file with unique name.
    fn temp_file(content: &[u8]) -> (std::path::PathBuf, std::fs::File) {
        let mut n = 0u64;
        loop {
            let path = std::env::temp_dir().join(format!("rivex_sendfile_{n}.tmp"));
            if !path.exists() {
                std::fs::write(&path, content).unwrap();
                let file = std::fs::File::open(&path).unwrap();
                return (path, file);
            }
            n += 1;
        }
    }

    #[test]
    fn test_sendfile_to_socket() {
        let content = b"hello sendfile!";
        let (path, _file) = temp_file(content);
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let _accepter = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = vec![0u8; 4096];
            let n = stream.read(&mut buf).unwrap();
            assert_eq!(&buf[..n], content);
        });

        let stream = std::net::TcpStream::connect(addr).unwrap();
        let n = sendfile_to_socket(&stream, &path).unwrap();
        assert_eq!(n, content.len() as u64);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn test_sendfile_nonexistent() {
        let path = std::env::temp_dir().join("__rivex_nonexistent__");
        // Connect to a likely-unused port (will fail but that's OK)
        let result = sendfile_to_socket(
            &std::net::TcpStream::connect("127.0.0.1:1").unwrap_or(
                // If connect fails, use a dummy fd
                std::net::TcpStream::connect("127.0.0.1:9").unwrap_or(
                    // Last resort - create a loopback pair
                    {
                        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
                        let a = listener.local_addr().unwrap();
                        let _t = std::thread::spawn(move || {
                            let _ = listener.accept();
                        });
                        std::net::TcpStream::connect(a).unwrap()
                    }
                )
            ),
            &path,
        );
        // Should fail because file doesn't exist
        assert!(result.is_err());
    }

}
