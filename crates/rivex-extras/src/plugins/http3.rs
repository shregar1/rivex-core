//! HTTP/3 (QUIC) transport for Rivex.
//!
//! Listens on a UDP socket via `quinn`, accepts HTTP/3 streams
//! via `h3`, and forwards them into the request pipeline.
//!
//! ## Usage
//!
//! ```ignore
//! use rivex_extras::plugins::quic::QUICListener;
//!
//! QUICListener::bind("[::]:443", cert, key).await?.serve(state).await?;
//! ```

/// Result type for this module.
type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// A QUIC + HTTP/3 server listener.
pub struct QUICListener;

impl QUICListener {
    /// Bind a QUIC endpoint on `addr` with the given TLS certificate
    /// and private key (DER or PEM).
    pub async fn bind(
        _addr: &str,
        _cert: &[u8],
        _key: &[u8],
    ) -> Result<Self, BoxError> {
        // TODO: implement when the feature is enabled
        todo!("HTTP/3 not yet implemented")
    }

    /// Accept incoming HTTP/3 streams and dispatch them through the
    /// shared server state.
    pub async fn serve(
        self,
        _state: std::sync::Arc<()>,
    ) -> Result<(), BoxError> {
        todo!("HTTP/3 not yet implemented")
    }
}
