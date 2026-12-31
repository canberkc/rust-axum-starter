use super::router;
use crate::application::players::{PlayerService, tests::MemoryRepository};
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

const INPUT: &str =
    r#"{"name":"Marcin","lastname":"Gortat","team":"Magic","nationality":"Poland"}"#;

fn app() -> Router {
    router(PlayerService::new(MemoryRepository::default()))
}

async fn request(app: &Router, method: &str, path: &str, body: &str, status: StatusCode) -> String {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), status);
    if status == StatusCode::INTERNAL_SERVER_ERROR
        || (status == StatusCode::OK && path.starts_with("/players"))
    {
        assert_eq!(response.headers()["content-type"], "application/json");
    }
    String::from_utf8(to_bytes(response.into_body(), 4096).await.unwrap().to_vec()).unwrap()
}
async fn success(app: &Router, method: &str, path: &str, body: &str) -> Value {
    serde_json::from_str(&request(app, method, path, body, StatusCode::OK).await).unwrap()
}

#[tokio::test]
async fn plain_text_routes() {
    let app = app();
    assert_eq!(
        request(&app, "GET", "/", "", StatusCode::OK).await,
        "Rust AXUM"
    );
    assert_eq!(
        request(&app, "GET", "/healthcheck", "", StatusCode::OK).await,
        "Hi I am great, don't worry :)"
    );
}

#[tokio::test]
async fn player_lifecycle() {
    let app = app();
    let id: Uuid =
        serde_json::from_value(success(&app, "POST", "/players/player", INPUT).await).unwrap();
    let mut player: Value = serde_json::from_str(INPUT).unwrap();
    player["id"] = json!(id);
    assert_eq!(success(&app, "GET", "/players", "").await, json!([player]));
    let path = format!("/players/{id}");
    assert_eq!(
        success(&app, "DELETE", &path, "").await,
        json!({"message":format!("Player with id: {id} has been deleted.")})
    );
    assert_eq!(
        success(&app, "DELETE", &path, "").await,
        json!({"status":"fail","message":format!("Note with ID: {id} not found")})
    );
    assert_eq!(success(&app, "GET", "/players", "").await, json!([]));
}

#[tokio::test]
async fn rejects_invalid_inputs() {
    let app = app();
    request(
        &app,
        "DELETE",
        "/players/invalid",
        "",
        StatusCode::BAD_REQUEST,
    )
    .await;
    request(
        &app,
        "POST",
        "/players/player",
        "{",
        StatusCode::BAD_REQUEST,
    )
    .await;
    request(
        &app,
        "POST",
        "/players/player",
        "{}",
        StatusCode::UNPROCESSABLE_ENTITY,
    )
    .await;
}

#[tokio::test]
async fn storage_failures_are_generic() {
    let app = router(PlayerService::new(MemoryRepository {
        fail: true,
        ..Default::default()
    }));
    for (method, path, input) in [
        ("GET", "/players", ""),
        ("POST", "/players/player", INPUT),
        (
            "DELETE",
            "/players/00000000-0000-0000-0000-000000000000",
            "",
        ),
    ] {
        let body = request(&app, method, path, input, StatusCode::INTERNAL_SERVER_ERROR).await;
        assert_eq!(
            serde_json::from_str::<Value>(&body).unwrap(),
            json!({"message":"Database operation failed"})
        );
    }
}
