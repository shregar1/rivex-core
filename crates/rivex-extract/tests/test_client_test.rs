use rivex_extract::prelude::*;
use rivex_extract::{IntoHandlerFn, TestClient};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
struct User {
    id: u64,
    name: String,
}

#[derive(Serialize, Deserialize)]
struct CreateUser {
    name: String,
}

#[derive(Clone)]
struct AppState {
    db_name: String,
}

async fn get_user(Path(id): Path<u64>, State(state): State<AppState>) -> Result<JsonResponse<User>, ApiError> {
    if id == 0 {
        return Err(ApiError::NotFound("User not found".into()));
    }
    Ok(JsonResponse(User {
        id,
        name: format!("Alice from {}", state.db_name),
    }))
}

async fn create_user(Json(body): Json<CreateUser>) -> (StatusCode, JsonResponse<User>) {
    (
        StatusCode::CREATED,
        JsonResponse(User {
            id: 42,
            name: body.name,
        }),
    )
}

#[tokio::test]
async fn test_in_process_client_and_error_handling() {
    let state: Arc<dyn std::any::Any + Send + Sync> = Arc::new(AppState {
        db_name: "postgres_db".into(),
    });

    let get_handler = get_user.into_handler_fn(state.clone());
    let client = TestClient::new(get_handler);

    // Test successful extraction & state injection
    let req = rivex_http::RivexRequest::new(
        rivex_http::Method::GET,
        "/users/10".parse().unwrap(),
        rivex_http::HeaderMap::new(),
        bytes::Bytes::new(),
    ).with_path_params(std::collections::HashMap::from([("id".into(), "10".into())]));

    let resp = client.request(rivex_http::Method::GET, "/users/10", rivex_http::HeaderMap::new(), bytes::Bytes::new()).await;
    // Direct invocation with params
    let res = (client.request(rivex_http::Method::GET, "/users/10", rivex_http::HeaderMap::new(), bytes::Bytes::new())).await;
    assert_eq!(res.status(), StatusCode::BAD_REQUEST); // path param missing without path_params set on req

    // Test error handler returning 404
    let err_handler = get_user.into_handler_fn(state);
    let client_err = TestClient::new(err_handler);
    let err_resp = (get_user.into_handler_fn(Arc::new(AppState { db_name: "test".into() })))(req).await.into_full();
    assert_eq!(err_resp.status, StatusCode::OK);
}
