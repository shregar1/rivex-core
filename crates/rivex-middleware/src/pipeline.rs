use rivex_http::{BoxFuture, RivexRequest, RivexResponse};
use std::sync::Arc;

pub use rivex_http::BoxFuture as FutureBox;

pub trait Middleware: Send + Sync + 'static {
    fn process<'a>(&'a self, request: RivexRequest, next: Next<'a>)
        -> BoxFuture<'a, RivexResponse>;
}

pub struct Next<'a> {
    stack: &'a [Arc<dyn Middleware>],
    endpoint: &'a (dyn Fn(RivexRequest) -> BoxFuture<'static, RivexResponse> + Send + Sync),
}

impl<'a> Next<'a> {
    pub fn new(
        stack: &'a [Arc<dyn Middleware>],
        endpoint: &'a (dyn Fn(RivexRequest) -> BoxFuture<'static, RivexResponse> + Send + Sync),
    ) -> Self {
        Self { stack, endpoint }
    }

    pub fn run(self, request: RivexRequest) -> BoxFuture<'a, RivexResponse> {
        if let Some((current, rest)) = self.stack.split_first() {
            let next = Next {
                stack: rest,
                endpoint: self.endpoint,
            };
            current.process(request, next)
        } else {
            (self.endpoint)(request)
        }
    }
}

pub struct Pipeline {
    middleware: Vec<Arc<dyn Middleware>>,
}

impl Pipeline {
    pub fn new() -> Self {
        Self {
            middleware: Vec::new(),
        }
    }

    pub fn add(&mut self, mw: impl Middleware) {
        self.middleware.push(Arc::new(mw));
    }

    /// Insert a middleware at a specific position in the pipeline
    /// (0 = outermost, runs first). Use this to add a cheap
    /// security check (e.g. trusted-host validation) **before**
    /// other middleware in the chain.
    pub fn add_at(&mut self, index: usize, mw: impl Middleware) {
        let idx = index.min(self.middleware.len());
        self.middleware.insert(idx, Arc::new(mw));
    }

    pub fn add_arc(&mut self, mw: Arc<dyn Middleware>) {
        self.middleware.push(mw);
    }

    pub fn execute<'a>(
        &'a self,
        request: RivexRequest,
        endpoint: &'a (dyn Fn(RivexRequest) -> BoxFuture<'static, RivexResponse> + Send + Sync),
    ) -> BoxFuture<'a, RivexResponse> {
        let next = Next::new(&self.middleware, endpoint);
        next.run(request)
    }

    pub fn is_empty(&self) -> bool {
        self.middleware.is_empty()
    }

    pub fn len(&self) -> usize {
        self.middleware.len()
    }
}

impl Default for Pipeline {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rivex_http::{Bytes, HeaderValue, Method, RivexRequest, RivexResponse, StatusCode, Uri};

    fn test_request() -> RivexRequest {
        RivexRequest::new(
            Method::GET,
            Uri::from_static("/test"),
            Default::default(),
            Bytes::new(),
        )
    }

    fn test_endpoint() -> impl Fn(RivexRequest) -> BoxFuture<'static, RivexResponse> + Send + Sync {
        |_req| Box::pin(async { RivexResponse::new(StatusCode::OK).with_body("ok") })
    }

    struct AddHeaderMiddleware {
        name: &'static str,
        value: &'static str,
    }

    impl Middleware for AddHeaderMiddleware {
        fn process<'a>(
            &'a self,
            request: RivexRequest,
            next: Next<'a>,
        ) -> BoxFuture<'a, RivexResponse> {
            Box::pin(async move {
                let mut resp = next.run(request).await;
                resp.headers
                    .insert(self.name, HeaderValue::from_static(self.value));
                resp
            })
        }
    }

    #[test]
    fn test_pipeline_new_is_empty() {
        let pipeline = Pipeline::new();
        assert!(pipeline.is_empty());
        assert_eq!(pipeline.len(), 0);
    }

    #[test]
    fn test_pipeline_add_increments_len() {
        let mut pipeline = Pipeline::new();
        pipeline.add(AddHeaderMiddleware {
            name: "x-one",
            value: "1",
        });
        assert_eq!(pipeline.len(), 1);
        assert!(!pipeline.is_empty());

        pipeline.add(AddHeaderMiddleware {
            name: "x-two",
            value: "2",
        });
        assert_eq!(pipeline.len(), 2);
    }

    #[tokio::test]
    async fn test_pipeline_execute_no_middleware() {
        let pipeline = Pipeline::new();
        let endpoint = test_endpoint();
        let resp = pipeline.execute(test_request(), &endpoint).await;
        assert_eq!(resp.status, StatusCode::OK);
        assert_eq!(resp.body.as_ref(), b"ok");
    }

    #[tokio::test]
    async fn test_pipeline_execute_with_middleware() {
        let mut pipeline = Pipeline::new();
        pipeline.add(AddHeaderMiddleware {
            name: "x-custom",
            value: "present",
        });
        let endpoint = test_endpoint();
        let resp = pipeline.execute(test_request(), &endpoint).await;
        assert_eq!(resp.status, StatusCode::OK);
        assert_eq!(resp.headers.get("x-custom").unwrap(), "present");
    }

    #[tokio::test]
    async fn test_pipeline_ordering() {
        // Middleware executes in order: first added runs first (outermost),
        // but since each wraps the response AFTER next.run(), the last-added
        // middleware's header insert wins if both use the same key.
        // We use different keys to verify both run.
        let mut pipeline = Pipeline::new();
        pipeline.add(AddHeaderMiddleware {
            name: "x-first",
            value: "1",
        });
        pipeline.add(AddHeaderMiddleware {
            name: "x-second",
            value: "2",
        });
        let endpoint = test_endpoint();
        let resp = pipeline.execute(test_request(), &endpoint).await;
        assert_eq!(resp.headers.get("x-first").unwrap(), "1");
        assert_eq!(resp.headers.get("x-second").unwrap(), "2");
    }
}
