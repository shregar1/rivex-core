use bytes::Bytes;
use http::Request;
use http_body::Body;
use http_body_util::{BodyExt, Full};
use hyper::body::Incoming;
use rivex_http::{
    BoxFuture, HeaderMap, HeaderName, HeaderValue, Method, RivexRequest, RivexResponse, StatusCode,
    Uri,
};
use std::convert::Infallible;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

pub type HandlerFn = Arc<dyn Fn(RivexRequest) -> BoxFuture<'static, HandlerResponse> + Send + Sync>;

pub enum HandlerResponse {
    Full(RivexResponse),
    Stream {
        status: StatusCode,
        headers: HeaderMap,
        body_rx: tokio::sync::mpsc::Receiver<Bytes>,
    },
}

impl From<RivexResponse> for HandlerResponse {
    fn from(r: RivexResponse) -> Self {
        HandlerResponse::Full(r)
    }
}

impl HandlerResponse {
    pub fn into_full(self) -> RivexResponse {
        match self {
            HandlerResponse::Full(r) => r,
            HandlerResponse::Stream {
                status, headers, ..
            } => RivexResponse {
                status,
                headers,
                body: Bytes::new(),
            },
        }
    }
}

pub(crate) struct ChannelBody {
    rx: tokio::sync::mpsc::Receiver<Bytes>,
}

impl http_body::Body for ChannelBody {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<http_body::Frame<Self::Data>, Self::Error>>> {
        match self.get_mut().rx.poll_recv(cx) {
            Poll::Ready(Some(data)) => Poll::Ready(Some(Ok(http_body::Frame::data(data)))),
            Poll::Ready(None) => Poll::Ready(None),
            Poll::Pending => Poll::Pending,
        }
    }
}

pub enum ResponseBody {
    Full(Full<Bytes>),
    Stream(ChannelBody),
    /// Pre-built body bytes for the const-route fast path. We emit
    /// them as a single data frame and rely on hyper's
    /// Content-Length computation (from the `size_hint`).
    Const(ConstBody),
}

impl Clone for ResponseBody {
    fn clone(&self) -> Self {
        match self {
            ResponseBody::Full(f) => ResponseBody::Full(f.clone()),
            // Stream is never cloned — it only exists during a streaming
            // response. If we ever hit this, it's a bug. But we can't
            // clone a mpsc::Receiver, so we return an empty Full.
            ResponseBody::Stream(_) => ResponseBody::Full(Full::new(Bytes::new())),
            ResponseBody::Const(c) => ResponseBody::Const(c.clone()),
        }
    }
}

/// `http_body::Body` adapter for the const-route fast path. Emits
/// the pre-built body bytes in a single data frame. Used by the
/// listener to avoid the per-request allocation of building a
/// `RivexResponse` and copying headers.
#[derive(Clone)]
pub struct ConstBody(pub Bytes);

impl Body for ConstBody {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
    ) -> Poll<Option<Result<http_body::Frame<Self::Data>, Self::Error>>> {
        let data = std::mem::take(&mut self.0);
        Poll::Ready(Some(Ok(http_body::Frame::data(data))))
    }

    fn is_end_stream(&self) -> bool {
        self.0.is_empty()
    }

    fn size_hint(&self) -> http_body::SizeHint {
        let mut hint = http_body::SizeHint::new();
        hint.set_exact(self.0.len() as u64);
        hint
    }
}

impl http_body::Body for ResponseBody {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<http_body::Frame<Self::Data>, Self::Error>>> {
        match self.get_mut() {
            ResponseBody::Full(body) => Pin::new(body).poll_frame(cx),
            ResponseBody::Stream(body) => Pin::new(body).poll_frame(cx),
            ResponseBody::Const(body) => Pin::new(body).poll_frame(cx),
        }
    }

    fn is_end_stream(&self) -> bool {
        match self {
            ResponseBody::Full(body) => body.is_end_stream(),
            ResponseBody::Stream(_) => false,
            ResponseBody::Const(body) => body.is_end_stream(),
        }
    }

    fn size_hint(&self) -> http_body::SizeHint {
        match self {
            ResponseBody::Full(body) => body.size_hint(),
            ResponseBody::Stream(_) => http_body::SizeHint::default(),
            ResponseBody::Const(body) => body.size_hint(),
        }
    }
}

pub(crate) async fn hyper_to_rivex_request(
    req: Request<Incoming>,
    remote_addr: SocketAddr,
) -> RivexRequest {
    let method = convert_method(req.method());
    let uri = convert_uri(req.uri());
    let headers = convert_headers(req.headers());

    let body = if matches!(method, Method::GET | Method::HEAD | Method::DELETE | Method::OPTIONS) {
        Bytes::new()
    } else {
        req
            .into_body()
            .collect()
            .await
            .map(|c| c.to_bytes())
            .unwrap_or_default()
    };

    RivexRequest::new(method, uri, headers, body).with_remote_addr(remote_addr)
}

pub(crate) fn handler_response_to_hyper(
    response: HandlerResponse,
) -> hyper::Response<ResponseBody> {
    match response {
        HandlerResponse::Full(res) => {
            let mut builder = hyper::Response::builder().status(res.status.as_u16());
            if let Some(headers) = builder.headers_mut() {
                copy_headers(&res.headers, headers);
            }
            builder
                .body(ResponseBody::Full(Full::new(res.body)))
                .unwrap_or_else(|_| error_response())
        }
        HandlerResponse::Stream {
            status,
            headers,
            body_rx,
        } => {
            let mut builder = hyper::Response::builder().status(status.as_u16());
            if let Some(hdrs) = builder.headers_mut() {
                copy_headers(&headers, hdrs);
            }
            builder
                .body(ResponseBody::Stream(ChannelBody { rx: body_rx }))
                .unwrap_or_else(|_| error_response())
        }
    }
}

fn error_response() -> hyper::Response<ResponseBody> {
    let mut resp = hyper::Response::new(ResponseBody::Full(Full::new(Bytes::from_static(
        b"Internal Server Error",
    ))));
    *resp.status_mut() = hyper::StatusCode::INTERNAL_SERVER_ERROR;
    resp
}

fn copy_headers(src: &HeaderMap, dst: &mut hyper::HeaderMap) {
    for (name, value) in src.iter() {
        if let (Ok(n), Ok(v)) = (
            hyper::header::HeaderName::from_bytes(name.as_str().as_bytes()),
            hyper::header::HeaderValue::from_bytes(value.as_bytes()),
        ) {
            dst.append(n, v);
        }
    }
}

fn convert_method(m: &hyper::Method) -> Method {
    match *m {
        hyper::Method::GET => Method::GET,
        hyper::Method::POST => Method::POST,
        hyper::Method::PUT => Method::PUT,
        hyper::Method::DELETE => Method::DELETE,
        hyper::Method::PATCH => Method::PATCH,
        hyper::Method::HEAD => Method::HEAD,
        hyper::Method::OPTIONS => Method::OPTIONS,
        hyper::Method::TRACE => Method::TRACE,
        hyper::Method::CONNECT => Method::CONNECT,
        _ => m.as_str().parse::<Method>().unwrap_or(Method::GET),
    }
}

fn convert_uri(u: &hyper::Uri) -> Uri {
    u.to_string()
        .parse()
        .unwrap_or_else(|_| Uri::from_static("/"))
}

fn convert_headers(h: &hyper::HeaderMap) -> HeaderMap {
    let mut headers = HeaderMap::new();
    for (name, value) in h.iter() {
        if let (Ok(n), Ok(v)) = (
            HeaderName::from_bytes(name.as_str().as_bytes()),
            HeaderValue::from_bytes(value.as_bytes()),
        ) {
            headers.append(n, v);
        }
    }
    headers
}
