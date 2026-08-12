use rivex_extract::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct Message {
    msg: String,
}

#[derive(Clone)]
struct StateConfig {
    env: String,
}

async fn hello(State(cfg): State<StateConfig>) -> JsonResponse<Message> {
    JsonResponse(Message {
        msg: format!("Hello from {}", cfg.env),
    })
}

#[tokio::test]
async fn test_app_builder() {
    let app = App::with_state(StateConfig {
        env: "production".into(),
    })
    .get("/hello", hello);

    let server = app.into_server();
    // Verify server can be constructed without panic
    assert!(server.security().is_none());
}
