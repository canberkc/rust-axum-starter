use crate::application::players::PlayerError;
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

impl IntoResponse for PlayerError {
    fn into_response(self) -> Response {
        match self {
            Self::Storage => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"message":"Database operation failed"})),
            )
                .into_response(),
        }
    }
}
