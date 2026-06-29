//! WebSocket upgrade + bidirectional bridge between the upgraded socket
//! and a user-provided handler.
//!
//! Architecture
//! ------------
//! When the HTTP listener spots a request with the upgrade headers on a
//! path that has a registered WebSocket handler:
//!
//! 1. We build a `101 Switching Protocols` response with the computed
//!    `Sec-WebSocket-Accept` header and the rest of the handshake.
//! 2. We grab the `hyper::upgrade::on(req)` future *before* returning the
//!    response (Hyper completes the upgrade once the response is
//!    flushed) and spawn a task that awaits it.
//! 3. The upgrade task splits the resulting `Upgraded` IO into a
//!    half-duplex pair, spawns a reader pump (raw bytes → decoded
//!    `Message`s → inbound `mpsc`) and a writer pump (outbound `mpsc` →
//!    encoded frames → raw bytes).
//! 4. The user handler runs to completion with a [`WsConnection`]
//!    holding the inbound `Receiver` and outbound `Sender`.
//!
//! The handler owns the lifetime of the conversation: when it returns
//! (or drops the connection), the channels close and the pumps wind
//! down.

use std::sync::Arc;

use bytes::Bytes;
use hyper::upgrade::Upgraded;
use hyper_util::rt::TokioIo;
use rivex_http::BoxFuture;
use rivex_ws::{decode_frame, encode_frame, Message};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc;

/// Inbound `Receiver` + outbound `Sender` handed to the user's handler.
pub struct WsConnection {
    pub in_rx: mpsc::Receiver<Message>,
    pub out_tx: mpsc::Sender<Message>,
}

/// Handler invoked on a successful WebSocket upgrade.
pub type WsHandlerFn = Arc<dyn Fn(WsConnection) -> BoxFuture<'static, ()> + Send + Sync>;

/// Drive the WebSocket protocol on an upgraded connection until either
/// side closes.
pub(crate) async fn run_ws_protocol(upgraded: Upgraded, handler: WsHandlerFn) {
    // Channel sizes are deliberately small — a slow handler shouldn't
    // be able to soak up huge memory by letting frames pile up. 32 is
    // the same sizing the streaming-response code uses for the
    // body channel.
    let (in_tx, in_rx) = mpsc::channel::<Message>(32);
    let (out_tx, out_rx) = mpsc::channel::<Message>(32);

    let io = TokioIo::new(upgraded);
    let (read_half, write_half) = tokio::io::split(io);

    let reader = tokio::spawn(reader_pump(read_half, in_tx, out_tx.clone()));
    let writer = tokio::spawn(writer_pump(write_half, out_rx));

    let conn = WsConnection { in_rx, out_tx };

    // Run the user handler. When it returns we need to break the reader
    // out of its blocked ``read.read()`` (the peer hasn't necessarily
    // closed yet), so abort it; dropping ``in_rx`` already ensured it
    // can't deliver new frames anyway. The writer pump then sees all
    // senders drop (handler's ``out_tx`` + reader's ``out_tx_for_pong``)
    // and exits naturally, flushing any pending Close frame on its way
    // out.
    handler(conn).await;
    reader.abort();
    let _ = writer.await;
}

async fn reader_pump<R>(
    mut read: R,
    in_tx: mpsc::Sender<Message>,
    out_tx_for_pong: mpsc::Sender<Message>,
) where
    R: tokio::io::AsyncRead + Unpin,
{
    let mut buf: Vec<u8> = Vec::with_capacity(4096);
    let mut chunk = [0u8; 4096];

    loop {
        match read.read(&mut chunk).await {
            Ok(0) => return,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(_) => return,
        }

        // Try to decode every complete frame currently in the buffer.
        loop {
            match decode_frame(&buf) {
                Ok(Some((msg, consumed))) => {
                    buf.drain(..consumed);
                    let is_close = matches!(msg, Message::Close(_));

                    // Auto-respond to control frames so the user handler
                    // only ever sees Text / Binary / Close. Ping → Pong
                    // mirrors the payload per RFC 6455 §5.5.3.
                    match &msg {
                        Message::Ping(payload) => {
                            let _ = out_tx_for_pong.send(Message::Pong(payload.clone())).await;
                            continue;
                        }
                        Message::Pong(_) => continue,
                        _ => {}
                    }

                    if in_tx.send(msg).await.is_err() {
                        return;
                    }
                    if is_close {
                        return;
                    }
                }
                Ok(None) => break, // need more bytes
                Err(_) => return,
            }
        }
    }
}

async fn writer_pump<W>(mut write: W, mut out_rx: mpsc::Receiver<Message>)
where
    W: tokio::io::AsyncWrite + Unpin,
{
    while let Some(msg) = out_rx.recv().await {
        let is_close = matches!(msg, Message::Close(_));
        let frame = encode_frame(&msg);
        if write.write_all(&frame).await.is_err() {
            return;
        }
        if is_close {
            let _ = write.shutdown().await;
            return;
        }
    }
    let _ = write.shutdown().await;
}

/// Build a 101 Switching Protocols response for an accepted upgrade.
pub(crate) fn switching_protocols_response(
    headers: hyper::HeaderMap,
) -> hyper::Response<crate::handler::ResponseBody> {
    let mut builder = hyper::Response::builder().status(101);
    if let Some(h) = builder.headers_mut() {
        for (k, v) in headers.iter() {
            h.insert(k.clone(), v.clone());
        }
    }
    builder
        .body(crate::handler::ResponseBody::Full(
            http_body_util::Full::new(Bytes::new()),
        ))
        .expect("101 response is always well-formed")
}
