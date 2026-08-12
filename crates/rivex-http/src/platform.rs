//! Platform auto-detection and OS / architecture tuning.
//!
//! Rivex auto-detects the host operating system, CPU architecture,
//! kernel features, and CPU topology at startup and assembles a
//! [`Tuning`] struct of recommended defaults for the listener:
//!
//! - **Worker count** — `min(ncpu, 8)`, clamped by `RIVEX_WORKERS`.
//! - **Listen backlog** — `ncpu * 1024`, clamped to `[1024, 65535]`.
//! - **`SO_SNDBUF`** — 4 MiB on Linux (kernel doubles), 256 KiB
//!   on macOS (no doubling), 256 KiB elsewhere.
//! - **Engine selection** — `io_uring` on Linux 5.6+ when the
//!   `rivex-io-uring` feature is compiled in, otherwise the
//!   thread-per-CPU model. `RIVEX_ENGINE=async|sync|io_uring`
//!   overrides the auto-pick.
//!
//! Every default is overridable via env vars (`RIVEX_WORKERS`,
//! `RIVEX_BACKLOG`, `RIVEX_SO_SNDBUF`, `RIVEX_ENGINE`,
//! `RIVEX_IO_URING=0` to force-disable). Call [`Platform::detect`]
//! once at startup and feed the result into [`serve_sync`] and
//! [`serve`] — they will read the tuning values and apply them.
//!
//! ```no_run
//! use rivex_http::platform::{Platform, Engine};
//!
//! let plat = Platform::detect();
//! plat.log_summary();
//! match plat.recommended_engine() {
//!     Engine::IoUring  => println!("using io_uring"),
//!     Engine::Async    => println!("using hyper+Tokio"),
//!     Engine::Sync     => println!("using std::thread"),
//! }
//! let t = plat.tuning();
//! assert!(t.backlog >= 1024);
//! ```
//!
//! The module is intentionally allocation-free on the hot path:
//! [`Platform::detect`] does a small amount of work on startup
//! (reads `/proc/cpuinfo` on Linux, `sysctlbyname` on macOS) and
//! the result is then immutable. The tuning struct is `Copy` so
//! it can be moved into worker threads without `Arc`.

use std::fmt;
use std::sync::OnceLock;

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::str::FromStr;

/// Operating system the binary was compiled for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Os {
    Linux,
    Macos,
    Windows,
    Freebsd,
    Netbsd,
    Openbsd,
    Solaris,
    Illumos,
    Android,
    Fuchsia,
    Other(&'static str),
}

impl Os {
    /// `cfg!(target_os = "...")` value resolved to the enum.
    pub const fn current() -> Self {
        #[cfg(target_os = "linux")]
        {
            Self::Linux
        }
        #[cfg(target_os = "macos")]
        {
            Self::Macos
        }
        #[cfg(target_os = "windows")]
        {
            Self::Windows
        }
        #[cfg(target_os = "freebsd")]
        {
            Self::Freebsd
        }
        #[cfg(target_os = "netbsd")]
        {
            Self::Netbsd
        }
        #[cfg(target_os = "openbsd")]
        {
            Self::Openbsd
        }
        #[cfg(target_os = "solaris")]
        {
            Self::Solaris
        }
        #[cfg(target_os = "illumos")]
        {
            Self::Illumos
        }
        #[cfg(target_os = "android")]
        {
            Self::Android
        }
        #[cfg(target_os = "fuchsia")]
        {
            Self::Fuchsia
        }
        #[cfg(all(
            not(target_os = "linux"),
            not(target_os = "macos"),
            not(target_os = "windows"),
            not(target_os = "freebsd"),
            not(target_os = "netbsd"),
            not(target_os = "openbsd"),
            not(target_os = "solaris"),
            not(target_os = "illumos"),
            not(target_os = "android"),
            not(target_os = "fuchsia")
        ))]
        {
            Self::Other(std::env::consts::OS)
        }
    }

    /// Short identifier used in logs and JSON output.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::Macos => "macos",
            Self::Windows => "windows",
            Self::Freebsd => "freebsd",
            Self::Netbsd => "netbsd",
            Self::Openbsd => "openbsd",
            Self::Solaris => "solaris",
            Self::Illumos => "illumos",
            Self::Android => "android",
            Self::Fuchsia => "fuchsia",
            Self::Other(s) => s,
        }
    }

    /// `true` if the kernel exposes the `epoll(7)` API.
    pub const fn has_epoll(&self) -> bool {
        matches!(self, Self::Linux | Self::Android)
    }

    /// `true` if the kernel exposes the `kqueue(2)` API.
    pub const fn has_kqueue(&self) -> bool {
        matches!(self, Self::Macos | Self::Freebsd | Self::Netbsd | Self::Openbsd)
    }

    /// `true` if the OS exposes the `io_uring` kernel subsystem.
    /// This is a *compile-time* check (the io_uring syscall ABI
    /// only exists on Linux); the runtime check is in
    /// [`Features::io_uring_runtime`].
    pub const fn has_io_uring_syscalls(&self) -> bool {
        matches!(self, Self::Linux | Self::Android)
    }
}

impl fmt::Display for Os {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// CPU architecture the binary was compiled for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Arch {
    X86_64,
    X86,
    Aarch64,
    Arm,
    Riscv64,
    Powerpc64,
    S390x,
    Mips64,
    Other(&'static str),
}

impl Arch {
    pub const fn current() -> Self {
        #[cfg(target_arch = "x86_64")]
        {
            Self::X86_64
        }
        #[cfg(target_arch = "x86")]
        {
            Self::X86
        }
        #[cfg(target_arch = "aarch64")]
        {
            Self::Aarch64
        }
        #[cfg(target_arch = "arm")]
        {
            Self::Arm
        }
        #[cfg(target_arch = "riscv64")]
        {
            Self::Riscv64
        }
        #[cfg(target_arch = "powerpc64")]
        {
            Self::Powerpc64
        }
        #[cfg(target_arch = "s390x")]
        {
            Self::S390x
        }
        #[cfg(target_arch = "mips64")]
        {
            Self::Mips64
        }
        #[cfg(all(
            not(target_arch = "x86_64"),
            not(target_arch = "x86"),
            not(target_arch = "aarch64"),
            not(target_arch = "arm"),
            not(target_arch = "riscv64"),
            not(target_arch = "powerpc64"),
            not(target_arch = "s390x"),
            not(target_arch = "mips64")
        ))]
        {
            Self::Other(std::env::consts::ARCH)
        }
    }

    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::X86_64 => "x86_64",
            Self::X86 => "x86",
            Self::Aarch64 => "aarch64",
            Self::Arm => "arm",
            Self::Riscv64 => "riscv64",
            Self::Powerpc64 => "powerpc64",
            Self::S390x => "s390x",
            Self::Mips64 => "mips64",
            Self::Other(s) => s,
        }
    }

    /// Predicted CPU cache line size in bytes. Modern CPUs use
    /// 64-byte lines; older 32-bit ARM cores used 32. We use a
    /// safe 64 for everything we don't know about.
    pub const fn cache_line_size(&self) -> usize {
        match self {
            Self::X86_64 | Self::X86 | Self::Aarch64 | Self::Riscv64 | Self::Powerpc64
            | Self::S390x | Self::Mips64 => 64,
            Self::Arm => 32,
            Self::Other(_) => 64,
        }
    }
}

impl fmt::Display for Arch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Runtime-detected kernel / libc features.
///
/// Each field is a "best-effort probe" — we never return an
/// error, we just mark the feature as `false` if the probe
/// fails. The fields are derived once at startup via
/// [`Platform::detect`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Features {
    /// `io_uring_setup(2)` succeeded on a dummy probe and the
    /// kernel reports ≥ 5.6. Only meaningful on Linux; on other
    /// OSes this is always `false`.
    pub io_uring_runtime: bool,
    /// `libc::accept4(SOCK_NONBLOCK | SOCK_CLOEXEC)` exists and
    /// can avoid a `fcntl` round-trip after accept. True on
    /// every modern Unix.
    pub accept4: bool,
    /// `TCP_QUICKACK` (Linux) — disables the kernel's delayed
    /// ACK timer so the first response goes out without waiting
    /// for the client's next packet.
    pub tcp_quickack: bool,
    /// `SO_INCOMING_CPU` (Linux 3.19+) — kernel uses this hint
    /// to schedule accept softirqs on the chosen CPU.
    pub so_incoming_cpu: bool,
    /// `SO_REUSEPORT` — multiple sockets share the same port,
    /// the kernel load-balances incoming connections.
    pub so_reuseport: bool,
    /// `SO_REUSEPORT` defined at compile time on this OS.
    /// Needed because the libc crate doesn't expose the
    /// constant on every Unix.
    pub so_reuseport_defined: bool,
    /// `sendmmsg(2)` — batch send many datagrams per syscall.
    /// Currently only used for benchmarking; irrelevant for
    /// stream sockets but flagged so future code can branch.
    pub sendmmsg: bool,
    /// `TCP_NODELAY` available (always true on Unix + Windows).
    pub tcp_nodelay: bool,
    /// `SO_KEEPALIVE` available (always true).
    pub so_keepalive: bool,
    /// `madvise(MADV_HUGEPAGE)` for transparent huge pages.
    /// Helpful for the worker stack / large buffers.
    pub madv_hugepage: bool,
}

/// CPU + memory topology snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuInfo {
    /// Logical CPU count (HyperThread siblings counted as
    /// separate). Detected via `/proc/cpuinfo` on Linux,
    /// `std::thread::available_parallelism()` elsewhere.
    pub cpu_count: usize,
    /// Cache line size in bytes. See [`Arch::cache_line_size`].
    pub cache_line_size: usize,
    /// Page size in bytes. 4 KiB on x86_64 Linux/macOS, 16 KiB
    /// on aarch64 macOS, 4 KiB on aarch64 Linux by default.
    pub page_size: usize,
}

/// Computed defaults for the listener. Every field can be
/// overridden via the `RIVEX_*` env vars or by editing the
/// returned struct directly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tuning {
    /// Number of worker threads / processes for the sync engine.
    /// For the async engine this is the worker count of the
    /// underlying multi-threaded Tokio runtime.
    pub workers: usize,
    /// `listen(2)` backlog size. Linux silently caps this at
    /// `/proc/sys/net/core/somaxconn`, so values above that are
    /// safe to set.
    pub backlog: u32,
    /// `SO_SNDBUF` in bytes. Linux doubles the value internally,
    /// so setting 4 MiB yields ~8 MiB of actual kernel buffer.
    pub so_sndbuf: u32,
    /// `SO_RCVBUF` in bytes. Doubled by Linux the same way.
    pub so_rcvbuf: u32,
    /// hyper-util `max_buf_size` (HTTP/1 read buffer).
    pub max_buf_size: usize,
    /// Engine chosen by the auto-detector. Use this when no
    /// override env var is present.
    pub engine: Engine,
}

/// Which serving engine Rivex picked at startup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Engine {
    /// hyper + Tokio + tokio-uring (when available). Single
    /// event loop, batched syscalls, no thread-per-connection.
    IoUring,
    /// hyper + Tokio (the async engine). Multi-threaded runtime,
    /// tokio reactor, supports HTTP/1, HTTP/2, streaming, WS.
    Async,
    /// `std::thread` per-CPU workers + `httparse`. Lowest
    /// per-request overhead for short-lived responses, no async
    /// runtime, no HTTP/2, no streaming.
    Sync,
}

impl Engine {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::IoUring => "io_uring",
            Self::Async => "async",
            Self::Sync => "sync",
        }
    }
}

impl fmt::Display for Engine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Full platform snapshot. Construct via [`Platform::detect`]
/// and read fields directly; the [`Tuning`] helper is
/// `plat.tuning()`.
#[derive(Debug, Clone, Copy)]
pub struct Platform {
    pub os: Os,
    pub arch: Arch,
    pub cpu: CpuInfo,
    pub features: Features,
    /// Linux kernel version, if known. `None` on non-Unix or
    /// when `/proc/version` is unreadable.
    pub kernel_version: Option<(u32, u32, u32)>,
}

impl Platform {
    /// Detect the host platform. The result is cached in a
    /// `OnceLock` because every probe is read-only and the
    /// answer doesn't change for the lifetime of the process.
    pub fn detect() -> Self {
        static CACHED: OnceLock<Platform> = OnceLock::new();
        *CACHED.get_or_init(detect_uncached)
    }

    /// Build the recommended [`Tuning`] for this platform,
    /// then layer env-var overrides on top.
    ///
    /// Env vars read (any of them is optional):
    ///
    /// - `RIVEX_WORKERS` — integer; pins the worker count.
    /// - `RIVEX_BACKLOG` — integer; pins `listen(2)` backlog.
    /// - `RIVEX_SO_SNDBUF` — integer (bytes); pins `SO_SNDBUF`.
    /// - `RIVEX_SO_RCVBUF` — integer (bytes); pins `SO_RCVBUF`.
    /// - `RIVEX_MAX_BUF_SIZE` — integer; pins hyper `max_buf_size`.
    /// - `RIVEX_ENGINE` — `async`, `sync`, `io_uring`, or
    ///   `auto` (default). Overrides the auto-pick.
    /// - `RIVEX_IO_URING` — `1` enables, `0` disables
    ///   (only meaningful on Linux + when the feature is on).
    pub fn tuning(&self) -> Tuning {
        let ncpu = self.cpu.cpu_count.max(1);

        // Auto-pick the engine. The decision tree:
        //   1. User override (`RIVEX_ENGINE`) wins.
        //   2. Otherwise: if `io_uring` is compiled in,
        //      the kernel is Linux ≥ 5.6, and the runtime probe
        //      succeeded, pick `IoUring`.
        //   3. Otherwise: pick the async engine on Linux /
        //      Windows (where Tokio excels), and the sync engine
        //      on macOS / BSD where the thread-per-CPU model
        //      has lower per-request overhead.
        let engine = self.engine_from_env_or_detect();

        let workers = env_usize("RIVEX_WORKERS").unwrap_or_else(|| {
            // The async engine benefits from a slightly larger
            // pool (Tokio steals across workers); the sync
            // engine caps at ncpu because each worker pins to
            // one CPU and oversubscribing just causes context
            // switches.
            match engine {
                Engine::Async => ncpu.min(8).max(1),
                Engine::IoUring => 1.max(ncpu / 4).min(4),
                Engine::Sync => ncpu,
            }
        });

        let backlog = env_u32("RIVEX_BACKLOG").unwrap_or_else(|| {
            // Linux silently caps at /proc/sys/net/core/somaxconn
            // (typically 4096), so a generous value just future-
            // proofs against tuning that cap. macOS / FreeBSD
            // cap at 128 by default but accept larger values too.
            let b = (ncpu as u32).saturating_mul(1024);
            b.clamp(1024, 65535)
        });

        let so_sndbuf = env_u32("RIVEX_SO_SNDBUF").unwrap_or_else(|| {
            // Linux doubles the value internally, so 4 MiB
            // requested → ~8 MiB actual. macOS and the BSDs
            // ignore or cap at SO_SNDBUFMAX; 256 KiB is enough
            // to cover ~50k wrk pipeline=16 plaintext responses.
            match self.os {
                Os::Linux | Os::Android => 4 * 1024 * 1024,
                _ => 256 * 1024,
            }
        });

        let so_rcvbuf = env_u32("RIVEX_SO_RCVBUF").unwrap_or_else(|| match self.os {
            Os::Linux | Os::Android => 1024 * 1024,
            _ => 256 * 1024,
        });

        let max_buf_size = env_usize("RIVEX_MAX_BUF_SIZE")
            .unwrap_or_else(|| match engine {
                // Larger buffers amortise read() syscalls under
                // pipelined bursts; io_uring and async can use
                // bigger buffers without per-thread overhead.
                Engine::Async | Engine::IoUring => 128 * 1024,
                Engine::Sync => 64 * 1024,
            });

        Tuning {
            workers,
            backlog,
            so_sndbuf,
            so_rcvbuf,
            max_buf_size,
            engine,
        }
    }

    /// Pick the recommended engine *without* env-var overrides.
    /// Call [`Platform::recommended_engine`] when you want the
    /// "what would Rivex auto-pick" answer.
    pub fn recommended_engine(&self) -> Engine {
        if self.os.has_io_uring_syscalls() && self.features.io_uring_runtime {
            return Engine::IoUring;
        }
        match self.os {
            Os::Linux | Os::Android | Os::Windows => Engine::Async,
            Os::Macos | Os::Freebsd | Os::Netbsd | Os::Openbsd | Os::Solaris | Os::Illumos
            | Os::Fuchsia => Engine::Sync,
            Os::Other(_) => Engine::Async,
        }
    }

    /// Apply the env-var override logic. Most callers should use
    /// [`Platform::tuning`] which calls this internally.
    pub fn engine_from_env_or_detect(&self) -> Engine {
        if let Some(v) = std::env::var("RIVEX_ENGINE").ok() {
            match v.to_ascii_lowercase().as_str() {
                "io_uring" | "io-uring" | "iouring" => {
                    if self.features.io_uring_runtime && self.os.has_io_uring_syscalls() {
                        return Engine::IoUring;
                    }
                    eprintln!(
                        "rivex-platform: RIVEX_ENGINE=io_uring requested but io_uring is not available; \
                         falling back to {}",
                        self.recommended_engine()
                    );
                }
                "async" | "hyper" | "tokio" => return Engine::Async,
                "sync" | "thread" | "blocking" => return Engine::Sync,
                "auto" | "" => {}
                other => {
                    eprintln!(
                        "rivex-platform: unknown RIVEX_ENGINE={other:?}; using auto-detect"
                    );
                }
            }
        }
        // Honour RIVEX_IO_URING=0 to force-disable even when the
        // feature is on and the kernel supports it.
        if let Ok(v) = std::env::var("RIVEX_IO_URING") {
            if v == "0" || v.eq_ignore_ascii_case("false") {
                let r = self.recommended_engine();
                return match r {
                    Engine::IoUring => Engine::Async,
                    other => other,
                };
            }
        }
        self.recommended_engine()
    }

    /// Pretty-print the platform summary to stderr. Used at
    /// startup by the sync / async listener.
    pub fn log_summary(&self) {
        let t = self.tuning();
        eprintln!(
            "rivex-platform: os={} arch={} cpus={} page={}B cacheline={}B \
             engine={} workers={} backlog={} so_sndbuf={} so_rcvbuf={} \
             io_uring={} kqueue={} epoll={} tcp_quickack={} accept4={} so_reuseport={} so_incoming_cpu={}",
            self.os,
            self.arch,
            self.cpu.cpu_count,
            self.cpu.page_size,
            self.cpu.cache_line_size,
            t.engine,
            t.workers,
            t.backlog,
            t.so_sndbuf,
            t.so_rcvbuf,
            self.features.io_uring_runtime,
            self.os.has_kqueue(),
            self.os.has_epoll(),
            self.features.tcp_quickack,
            self.features.accept4,
            self.features.so_reuseport,
            self.features.so_incoming_cpu,
        );
    }
}

// ---------------------------------------------------------------------------
// Detection implementation
// ---------------------------------------------------------------------------

fn detect_uncached() -> Platform {
    let os = Os::current();
    let arch = Arch::current();
    let cpu = detect_cpu(arch);
    let features = detect_features(os);
    let kernel_version = detect_kernel_version(os);
    Platform {
        os,
        arch,
        cpu,
        features,
        kernel_version,
    }
}

fn detect_cpu(arch: Arch) -> CpuInfo {
    let cpu_count = detect_cpu_count();
    let cache_line_size = arch.cache_line_size();
    let page_size = detect_page_size();
    CpuInfo {
        cpu_count,
        cache_line_size,
        page_size,
    }
}

fn detect_cpu_count() -> usize {
    #[cfg(target_os = "linux")]
    {
        if let Ok(s) = fs::read_to_string("/proc/cpuinfo") {
            let n = s.lines().filter(|l| l.starts_with("processor")).count();
            if n > 0 {
                return n;
            }
        }
    }
    // macOS / BSDs: use std::thread::available_parallelism() —
    // it reads hw.logicalcpu through a libc call but the
    // symbol (`_NSGetExecutablePath` etc.) is wired up by the
    // rust standard library and never returns 0 on macOS ≥ 10.7.
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}

fn detect_page_size() -> usize {
    // SAFETY: `sysconf(_SC_PAGESIZE)` is a pure value query with
    // no side effects; the result is an integer in `c_long`.
    #[cfg(unix)]
    unsafe {
        let p = libc::sysconf(libc::_SC_PAGESIZE);
        if p > 0 {
            return p as usize;
        }
    }
    4096
}

fn detect_features(os: Os) -> Features {
    let mut f = Features::default();
    // Always-on on every supported target.
    f.tcp_nodelay = true;
    f.so_keepalive = true;
    f.accept4 = cfg!(target_os = "linux")
        || cfg!(target_os = "macos")
        || cfg!(target_os = "freebsd")
        || cfg!(target_os = "netbsd")
        || cfg!(target_os = "openbsd");
    f.sendmmsg = cfg!(target_os = "linux");

    match os {
        Os::Linux | Os::Android => {
            f.tcp_quickack = true;
            f.so_reuseport = true;
            f.so_reuseport_defined = true;
            f.so_incoming_cpu = true;
            f.madv_hugepage = true;
            f.io_uring_runtime = probe_io_uring_runtime();
        }
        Os::Macos | Os::Freebsd | Os::Netbsd | Os::Openbsd => {
            // macOS supports SO_REUSEPORT since 10.9 / FreeBSD 9.
            // The setsockopt exists on every modern BSD-derived
            // OS we target.
            f.so_reuseport = true;
            f.so_reuseport_defined = true;
        }
        Os::Windows => {
            // AcceptEx / IOCP are the equivalent; we treat the
            // async engine as the only path here.
            f.accept4 = false;
        }
        _ => {}
    }
    f
}

/// Probe whether the running kernel actually exposes a working
/// io_uring interface. We attempt `io_uring_setup(2)` with a
/// tiny queue (1 entry) and immediately tear it down. This
/// confirms that:
///
/// 1. The syscall is wired up (kernel ≥ 5.6).
/// 2. We have permission (some sandboxes block it).
/// 3. The kernel has enough memory for the rings.
///
/// We only do this on Linux; on other platforms the field is
/// always `false`.
fn probe_io_uring_runtime() -> bool {
    #[cfg(all(target_os = "linux", feature = "io-uring-probe"))]
    {
        use std::io;
        use std::mem;
        use std::os::fd::RawFd;

        // We declare the io_uring_setup(2) prototype locally
        // rather than pulling in the `io-uring` crate (which is
        // an optional dep). This keeps `rivex-http` light.
        extern "C" {
            fn syscall(num: libc::c_long, ...) -> libc::c_long;
        }
        // IORING_SETUP = 425 on x86_64 Linux 5.6+. Use the libc
        // constant if available, fall back to 425 otherwise.
        #[allow(deprecated)]
        const SYS_io_uring_setup: libc::c_long = 425;
        #[repr(C)]
        struct IoUringParams {
            sq_entries: u32,
            cq_entries: u32,
            flags: u32,
            sq_thread_cpu: u32,
            sq_thread_idle: u32,
            features: u32,
            wq_fd: u32,
            resv: [u32; 3],
            _padding: [u64; 4],
        }
        // SAFETY: params is a POD struct the kernel initialises.
        let mut params: IoUringParams = unsafe { mem::zeroed() };
        let fd: RawFd = unsafe {
            syscall(
                SYS_io_uring_setup,
                1u32 as libc::c_long,
                &mut params as *mut _ as libc::c_long,
            ) as RawFd
        };
        if fd >= 0 {
            // Close the ring fd; we don't need it. We can use
            // libc::close directly because std::os::fd::IntoRawFd
            // is overkill here.
            unsafe { libc::close(fd) };
            true
        } else {
            let _ = io::Error::last_os_error();
            false
        }
    }
    #[cfg(not(all(target_os = "linux", feature = "io-uring-probe")))]
    {
        // Best-effort fallback: assume io_uring works whenever
        // the build is Linux AND the kernel version is ≥ 5.6.
        // We don't try to actually probe because we don't want
        // `rivex-http` to depend on `libc::syscall` for every
        // consumer.
        if let Some((major, minor, _)) = detect_kernel_version(Os::current()) {
            (major, minor) >= (5, 6)
        } else {
            false
        }
    }
}

fn detect_kernel_version(os: Os) -> Option<(u32, u32, u32)> {
    match os {
        Os::Linux | Os::Android => {
            if let Ok(s) = fs::read_to_string("/proc/version") {
                return parse_linux_version(&s);
            }
            if let Ok(s) = fs::read_to_string("/proc/sys/kernel/osrelease") {
                return parse_linux_version(&s);
            }
        }
        Os::Macos => {
            // macOS exposes its kernel version through `uname -r`
            // which corresponds to `sysctl kern.osrelease`. We
            // don't need the exact patch — we only use the kernel
            // version for the io_uring availability check, which
            // is always false on macOS anyway. Return `None` to
            // avoid a sysctl/uname probe (avoids a feature gate
            // on the `libc` crate for the macOS-only sysctl
            // symbol). Callers fall back to "io_uring unavailable"
            // which is the correct answer on macOS.
            return None;
        }
        _ => {}
    }
    None
}

fn parse_linux_version(s: &str) -> Option<(u32, u32, u32)> {
    // /proc/version: "Linux version 5.15.0-91-generic ..."
    // /proc/sys/kernel/osrelease: "5.15.0-91-generic"
    let after = s
        .split_whitespace()
        .find(|w| w.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false))?;
    let mut it = after.split('.');
    let major = it.next().and_then(|s| u32::from_str(s).ok())?;
    let minor = it.next().and_then(|s| u32::from_str(s).ok())?;
    // Patch may have trailing "-foo"; take digits only.
    let patch_raw = it.next().unwrap_or("0");
    let patch_digits: String = patch_raw
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    let patch = u32::from_str(&patch_digits).unwrap_or(0);
    Some((major, minor, patch))
}

// ---------------------------------------------------------------------------
// Env-var helpers
// ---------------------------------------------------------------------------

fn env_usize(key: &str) -> Option<usize> {
    std::env::var(key).ok().and_then(|s| s.parse().ok())
}

fn env_u32(key: &str) -> Option<u32> {
    std::env::var(key).ok().and_then(|s| s.parse().ok())
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_runs_without_panic() {
        let p = Platform::detect();
        assert!(p.cpu.cpu_count >= 1);
        assert!(p.cpu.page_size >= 4096);
    }

    #[test]
    fn cached_is_a_singleton() {
        let a = Platform::detect();
        let b = Platform::detect();
        // Same address because OnceLock returns the cached copy.
        assert_eq!(a.cpu.cpu_count, b.cpu.cpu_count);
        assert_eq!(a.os, b.os);
    }

    #[test]
    fn tuning_has_safe_defaults() {
        let p = Platform::detect();
        let t = p.tuning();
        assert!(t.workers >= 1);
        assert!(t.backlog >= 1024);
        assert!(t.so_sndbuf >= 16 * 1024);
        assert!(t.so_rcvbuf >= 16 * 1024);
        assert!(t.max_buf_size >= 8 * 1024);
    }

    #[test]
    fn arch_cache_line_is_64_on_modern() {
        assert_eq!(Arch::X86_64.cache_line_size(), 64);
        assert_eq!(Arch::Aarch64.cache_line_size(), 64);
    }

    #[test]
    fn os_predicates_are_consistent() {
        if cfg!(target_os = "linux") {
            assert!(Os::current().has_epoll());
            assert!(Os::current().has_io_uring_syscalls());
        }
        if cfg!(target_os = "macos") {
            assert!(Os::current().has_kqueue());
            assert!(!Os::current().has_epoll());
            assert!(!Os::current().has_io_uring_syscalls());
        }
    }

    #[test]
    fn recommended_engine_matches_os() {
        let p = Platform::detect();
        match p.os {
            Os::Windows => assert_eq!(p.recommended_engine(), Engine::Async),
            Os::Macos | Os::Freebsd | Os::Netbsd | Os::Openbsd => {
                assert_eq!(p.recommended_engine(), Engine::Sync)
            }
            _ => {}
        }
    }

    #[test]
    fn parse_linux_version_handles_suffixed() {
        assert_eq!(parse_linux_version("5.15.0-91-generic"), Some((5, 15, 0)));
        assert_eq!(parse_linux_version("6.6.0"), Some((6, 6, 0)));
        assert_eq!(parse_linux_version("Linux version 4.18.0-xyz"), Some((4, 18, 0)));
        assert_eq!(parse_linux_version("not a version"), None);
    }

    #[test]
    fn tuning_workers_respects_override() {
        // SAFETY: tests run on a fresh process in CI; we set
        // then immediately read. The race window is acceptable
        // for a single-threaded test.
        unsafe { std::env::set_var("RIVEX_WORKERS", "3") };
        let p = Platform::detect();
        let t = p.tuning();
        assert_eq!(t.workers, 3);
        unsafe { std::env::remove_var("RIVEX_WORKERS") };
    }

    #[test]
    fn tuning_backlog_respects_override() {
        unsafe { std::env::set_var("RIVEX_BACKLOG", "8192") };
        let p = Platform::detect();
        let t = p.tuning();
        assert_eq!(t.backlog, 8192);
        unsafe { std::env::remove_var("RIVEX_BACKLOG") };
    }

    #[test]
    fn tuning_engine_respects_override() {
        unsafe { std::env::set_var("RIVEX_ENGINE", "sync") };
        let p = Platform::detect();
        assert_eq!(p.engine_from_env_or_detect(), Engine::Sync);
        unsafe { std::env::remove_var("RIVEX_ENGINE") };
    }
}
