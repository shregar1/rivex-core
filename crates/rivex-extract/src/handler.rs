//! Handler trait and variadic generic implementations.

use rivex_http::{RivexRequest, RivexResponse};
use rivex_server::{HandlerFn, HandlerResponse};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use crate::extract::FromRequest;
use crate::response::into_response::IntoResponse;

/// Erased handler function type compatible with `rivex-server`.
pub type ErasedHandler = HandlerFn;

/// Ergonomic Handler trait allowing `async fn(...) -> impl IntoResponse` to act as Rivex route handlers.
pub trait Handler<Args>: Clone + Send + Sync + 'static {
    fn call(
        &self,
        req: RivexRequest,
        state: Arc<dyn std::any::Any + Send + Sync>,
    ) -> Pin<Box<dyn Future<Output = RivexResponse> + Send>>;
}

/// Helper trait to bridge `Handler` into `rivex-server`'s `HandlerFn`.
pub trait IntoHandlerFn<Args> {
    fn into_handler_fn(self, state: Arc<dyn std::any::Any + Send + Sync>) -> HandlerFn;
}

impl<H, Args> IntoHandlerFn<Args> for H
where
    H: Handler<Args>,
{
    fn into_handler_fn(self, state: Arc<dyn std::any::Any + Send + Sync>) -> HandlerFn {
        Arc::new(move |req: RivexRequest| {
            let h = self.clone();
            let st = state.clone();
            Box::pin(async move {
                let resp = h.call(req, st).await;
                HandlerResponse::Full(resp)
            })
        })
    }
}

// 0 parameters
impl<F, Fut, Res> Handler<()> for F
where
    F: Fn() -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Res> + Send + 'static,
    Res: IntoResponse,
{
    fn call(
        &self,
        _req: RivexRequest,
        _state: Arc<dyn std::any::Any + Send + Sync>,
    ) -> Pin<Box<dyn Future<Output = RivexResponse> + Send>> {
        let fut = (self)();
        Box::pin(async move { fut.await.into_response() })
    }
}

// 1 parameter
impl<F, Fut, Res, A1> Handler<(A1,)> for F
where
    F: Fn(A1) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Res> + Send + 'static,
    Res: IntoResponse,
    A1: FromRequest + Send + 'static,
{
    fn call(
        &self,
        req: RivexRequest,
        state: Arc<dyn std::any::Any + Send + Sync>,
    ) -> Pin<Box<dyn Future<Output = RivexResponse> + Send>> {
        let f = self.clone();
        Box::pin(async move {
            let a1 = match A1::from_request(&req, &state).await {
                Ok(val) => val,
                Err(rej) => return rej.into_response(),
            };
            f(a1).await.into_response()
        })
    }
}

// 2 parameters
impl<F, Fut, Res, A1, A2> Handler<(A1, A2)> for F
where
    F: Fn(A1, A2) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Res> + Send + 'static,
    Res: IntoResponse,
    A1: FromRequest + Send + 'static,
    A2: FromRequest + Send + 'static,
{
    fn call(
        &self,
        req: RivexRequest,
        state: Arc<dyn std::any::Any + Send + Sync>,
    ) -> Pin<Box<dyn Future<Output = RivexResponse> + Send>> {
        let f = self.clone();
        Box::pin(async move {
            let a1 = match A1::from_request(&req, &state).await {
                Ok(val) => val,
                Err(rej) => return rej.into_response(),
            };
            let a2 = match A2::from_request(&req, &state).await {
                Ok(val) => val,
                Err(rej) => return rej.into_response(),
            };
            f(a1, a2).await.into_response()
        })
    }
}

// 3 parameters
impl<F, Fut, Res, A1, A2, A3> Handler<(A1, A2, A3)> for F
where
    F: Fn(A1, A2, A3) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Res> + Send + 'static,
    Res: IntoResponse,
    A1: FromRequest + Send + 'static,
    A2: FromRequest + Send + 'static,
    A3: FromRequest + Send + 'static,
{
    fn call(
        &self,
        req: RivexRequest,
        state: Arc<dyn std::any::Any + Send + Sync>,
    ) -> Pin<Box<dyn Future<Output = RivexResponse> + Send>> {
        let f = self.clone();
        Box::pin(async move {
            let a1 = match A1::from_request(&req, &state).await { Ok(v) => v, Err(r) => return r.into_response() };
            let a2 = match A2::from_request(&req, &state).await { Ok(v) => v, Err(r) => return r.into_response() };
            let a3 = match A3::from_request(&req, &state).await { Ok(v) => v, Err(r) => return r.into_response() };
            f(a1, a2, a3).await.into_response()
        })
    }
}
