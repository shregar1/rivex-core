use rivex_extract::prelude::*;
use rivex_macros::{get, post};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct User {
    id: u64,
    name: String,
}

#[derive(Serialize, Deserialize)]
struct CreateUser {
    name: String,
}

#[get("/users/{id}")]
async fn get_user_handler(Path(id): Path<u64>) -> JsonResponse<User> {
    JsonResponse(User {
        id,
        name: "Alice".into(),
    })
}

#[post("/users")]
async fn create_user_handler(Json(body): Json<CreateUser>) -> (StatusCode, JsonResponse<User>) {
    (
        StatusCode::CREATED,
        JsonResponse(User {
            id: 100,
            name: body.name,
        }),
    )
}

#[tokio::test]
async fn test_macro_and_extractors() {
    assert_eq!(GET_USER_HANDLER_META.0, "GET");
    assert_eq!(GET_USER_HANDLER_META.1, "/users/{id}");
    assert_eq!(CREATE_USER_HANDLER_META.0, "POST");
    assert_eq!(CREATE_USER_HANDLER_META.1, "/users");
}
